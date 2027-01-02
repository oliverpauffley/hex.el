#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use texture::TextureSettings;
use graphics::Context;
use hexagon::grid::{GridConfig, GridType, Grid};
use std::os::raw;
use std::{
    ffi::{CStr, CString},
    slice,
};
 use graphics::glyph_cache::rusttype::GlyphCache;

mod canvas;
mod hexagon;


#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
pub static plugin_is_GPL_compatible: libc::c_int = 0;

unsafe fn intern(env: *mut emacs_env, name: &CStr) -> emacs_value {
    unsafe { (*env).intern.unwrap()(env, name.as_ptr()) }
}

unsafe fn call(env: *mut emacs_env, name: &CStr, args: &mut [emacs_value]) -> emacs_value {
    unsafe {
        let f = intern(env, name);
        (*env).funcall.unwrap()(env, f, args.len() as isize, args.as_mut_ptr())
    }
}

unsafe fn failed(env: *mut emacs_env) -> bool {
    unsafe { (*env).non_local_exit_check.unwrap()(env) != 0 }
}

#[unsafe(no_mangle)]
pub extern "C" fn get_environment(ert: *mut emacs_runtime) -> *mut emacs_env {
    unsafe {
        let get_env = (*ert)
            .get_environment
            .expect("cannot get emacs enviornment");
        get_env(ert)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn emacs_module_init(ert: *mut emacs_runtime) -> libc::c_int {
    unsafe {
        let env = get_environment(ert);

        let make_function = (*env).make_function.expect("cannot get make_function");
        let update_pixels = make_function(
            env,
            2,
            2,
            Some(update_pixel_buffer),
            c"This will color in a pixel buffer".as_ptr(),
            std::ptr::null_mut(),
        );

        let mod_name = intern(env, c"hexel");

        let pixel_name = new_function_name(env, "hexel", "update-pixel");

        let mut fset_third_args = [pixel_name, update_pixels];
        let mut provide_args = [mod_name];

        call(env, c"fset", fset_third_args.as_mut());
        call(env, c"provide", provide_args.as_mut());
        0
    }
}

fn new_function_name(
    env: *mut emacs_env,
    module_name: &str,
    function_name: &str,
) -> *mut emacs_value_tag {
    unsafe {
        let intern = (*env).intern.expect("could not get intern in main");

        let function_mod_name = format!("{}-{}", module_name, function_name);
        intern(env, CString::new(function_mod_name).unwrap().as_ptr())
    }
}

unsafe extern "C" fn update_pixel_buffer(
    env: *mut emacs_env,
    _nargs: isize,
    args: *mut emacs_value,
    _data: *mut raw::c_void,
) -> emacs_value {
    unsafe {
        let canvas = *args;
        let nil = intern(env, c"nil");

        // get the canvas size and data from emacs
        let plist = call(env, c"cdr", &mut [canvas]);
        let mut size = [0usize; 2];
        for (i, key) in [":data-width", ":data-height"].into_iter().enumerate() {
            let value = match plist_get(env, plist, key){
                Some(value) => value,
                None => return nil,
            };
            let n = (*env).extract_integer.unwrap()(env, value);
            if failed(env) || n <= 0 {
                return nil;
            }
            size[i] = n as usize;
        }
        let [width, height] = size;

        let pixels = (*env).canvas_data.unwrap()(env, canvas);
        if failed(env) || pixels.is_null() {
            return nil;
        }

        // build a canvas and mess with it.
        {
            let mut g = canvas::Canvas {
                buf: slice::from_raw_parts_mut(pixels, width * height),
                width,
                height,
            };
            let c = Context::new_abs(width as f64, height as f64);

            let font = "/Library/Fonts/Arial Unicode.ttf";
            let mut glyphs = GlyphCache::new(font, (), TextureSettings::new()).unwrap();

            let (g_type, config) = match get_hex_config(env, *args.add(1), width, height){
                Some((t,c)) => (t,c),
                None => return nil,
            };

            let grid = Grid::new(config, g_type);

            grid.draw(c,&mut glyphs,&mut g);
        }

        call(env, c"canvas-refresh", &mut [canvas]);
        nil
    }
}

pub extern "C" fn make_emacs_string<S>(env: *mut emacs_env, string: S) -> emacs_value
where
    S: Into<Vec<u8>>,
{
    let c_string = CString::new(string).unwrap();
    let len = c_string.as_bytes().len() as isize;
    unsafe { (*env).make_string.unwrap()(env, c_string.as_ptr(), len) }
}

// Copy an Emacs string into a Rust String.
unsafe fn get_string(env: *mut emacs_env, value: emacs_value) -> Option<String> {
    unsafe {
        let copy = (*env).copy_string_contents?;
        let mut len: isize = 0;
        if !copy(env, value, std::ptr::null_mut(), &mut len) {
            return None;
        }
        let mut buf = vec![0u8; len as usize];
        if !copy(env, value, buf.as_mut_ptr().cast(), &mut len) {
            return None;
        }
        buf.pop(); // drop the NUL
        Some(String::from_utf8_lossy(&buf).into_owned())
    }
}

/// parse the incoming emacs value into rust values
fn get_hex_config(env: *mut emacs_env, plist: *mut emacs_value_tag, c_width: usize, c_height: usize) -> Option<(GridType, GridConfig)> {
    unsafe {
        let g_type = plist_get(env, plist, ":grid_type")?;
        let g_type = get_string(env, g_type)?;

        let grid_type = match g_type.as_str() {
            "rectangle" =>  {
                let e_width = plist_get(env, plist, ":width")?;
                let width = (*env).extract_integer.unwrap()(env, e_width);
                let e_height = plist_get(env, plist, ":height")?;
                let height = (*env).extract_integer.unwrap()(env, e_height);

                GridType::Rectangle { width: width as usize, height: height as usize }
            }
            "hexagon" => {
                let e_size = plist_get(env, plist, ":size")?;
                let size = (*env).extract_integer.unwrap()(env, e_size);
                GridType::Hexagon { size: size as usize }
            }
            _ => {
                return None
            }
        };

        let mut config = GridConfig::builder().canvas_width(c_width).canvas_height(c_height);
        match plist_get(env, plist, ":border") {
            Some(b) => {
                let border = (*env).extract_integer.unwrap()(env, b);
                config = config.border(border as usize);
            }
            None => {},
        }

        match plist_get(env, plist, ":bg_color") {
            Some(bg) => {
        let color = (*env).extract_integer.unwrap()(env, bg);
                let color = color as u32;
                config = config.bg_color(canvas::from_argb(color));
            }
            None => {},
        }

        match plist_get(env, plist, ":labelled") {
            Some(l) => {
                let e_labelled = get_string(env, l)?;
                match e_labelled.as_str() {
                    "true" | "True" => config =config.coords_labelled(true),
                    _ => config =config.coords_labelled(false),

                }
            }
            None => {},
        }


        Some((grid_type, config.build()?))
    }
}


unsafe fn plist_get(env: *mut emacs_env, plist: emacs_value, key: &str) -> Option<emacs_value> {
    unsafe {
        let key = CString::new(key).ok()?;
        let key = intern(env, &key);
        let value = call(env, c"plist-get", &mut [plist, key]);

        if failed(env) || !(*env).is_not_nil?(env, value) {
            return None;
        }
        Some(value)
    }
}
