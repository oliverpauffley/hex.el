#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use graphics::{Context, polygon};
use graphics::{Transformed, circle_arc, ellipse, rectangle};
use hexagon::grid::{GridConfig, GridType, Grid};
use hexagon::point::{Point};
use hexagon::hexagon::{flat_hex_corner};
use std::os::raw;
use std::{
    ffi::{CStr, CString},
    slice,
};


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

unsafe extern "C" fn new_function_name(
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
        let color = (*env).extract_integer.unwrap()(env, *args.add(1));
        let color = color as u32;
        let nil = intern(env, c"nil");

        // get the canvas size and data from emacs
        let plist = call(env, c"cdr", &mut [canvas]);
        let mut size = [0usize; 2];
        for (i, key) in [c":data-width", c":data-height"].into_iter().enumerate() {
            let key = intern(env, key);
            let value = call(env, c"plist-get", &mut [plist, key]);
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
            graphics::clear(canvas::from_argb(color), &mut g);

            let config = GridConfig::builder().border(10).canvas_width(width).canvas_height(height).build().unwrap();

            let g_type = GridType::Rectangle{width: 20, height: 10};

            let grid = Grid::new(config, g_type);

            grid.draw(c,&mut g);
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

