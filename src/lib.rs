#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use graphics::{Context, DrawState, Graphics, ImageSize};
use graphics::{Transformed, circle_arc, clear, ellipse, rectangle};
use std::os::raw;
use std::{
    ffi::{CStr, CString},
    slice,
};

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
            let mut g = Canvas {
                buf: slice::from_raw_parts_mut(pixels, width * height),
                width,
                height,
            };
            let c = Context::new_abs(width as f64, height as f64);
            graphics::clear(from_argb(color), &mut g);

            // Rectangle at (x, y, width, height)
            rectangle(
                [0.25, 0.65, 0.95, 1.0],
                [50.0, 50.0, 180.0, 90.0],
                c.transform,
                &mut g,
            );

            // Filled circle/ellipse around a center point
            let center = ellipse::circle(320.0, 180.0, 45.0);
            ellipse([0.95, 0.55, 0.20, 1.0], center, c.transform, &mut g);

            // Rotated arc around a pivot
            let transform = c.transform.trans(140.0, 260.0).rot_rad(0.4);
            circle_arc(
                [0.90, 0.92, 0.96, 1.0],
                6.0,
                0.0,
                std::f64::consts::PI * 1.25,
                [-40.0, -40.0, 80.0, 80.0],
                transform,
                &mut g,
            );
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

pub struct Texture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl ImageSize for Texture {
    fn get_size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}

impl Texture {
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = ((u * self.width as f32) as u32).min(self.width - 1);
        let y = ((v * self.height as f32) as u32).min(self.height - 1);
        let i = ((y * self.width + x) * 4) as usize;
        std::array::from_fn(|c| self.rgba[i + c] as f32 / 255.0)
    }
}

/// An emacs canvas of pixels width x height.
struct Canvas<'a> {
    buf: &'a mut [u32],
    width: usize,
    height: usize,
}

/// edge returns a negative number when the point is on the left of the line and positive otherwise.
fn edge(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> f32 {
    (c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])
}

/// multiply two vectors.
fn mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    std::array::from_fn(|i| a[i] * b[i])
}

/// blend the old dst colour with new src colour
fn blend(dst: u32, src: [f32; 4]) -> u32 {
    let a = src[3].clamp(0.0, 1.0);
    let mix = |s: f32, shift: u32| {
        let d = ((dst >> shift) & 0xff) as f32;
        ((s * 255.0 * a + d * (1.0 - a)).round() as u32) << shift
    };
    0xff00_0000 | mix(src[0], 16) | mix(src[1], 8) | mix(src[2], 0)
}

/// Is a pixel on the inner side of the edge a -> b?
fn covers(a: [f32; 2], b: [f32; 2], e: f32) -> bool {
    let top = a[1] == b[1] && b[0] > a[0]; // flat, heading right
    let left = b[1] < a[1]; // heading up the screen
    e > 0.0 || (e == 0.0 && (top || left))
}

impl Canvas<'_> {
    fn triangle(&mut self, _: &DrawState, ndc: &[[f32; 2]], shade: impl Fn([f32; 3]) -> [f32; 4]) {
        let (w, h) = (self.width as f32, self.height as f32);

        // convert the normalized device coordinates to pixels
        let v: [[f32; 2]; 3] = std::array::from_fn(|i| {
            let [x, y] = ndc[i];
            [(x + 1.0) * 0.5 * w, (1.0 - y) * 0.5 * h]
        });

        let signed_area = edge(v[0], v[1], v[2]);
        // if the area is zero then we can't draw any triangles
        if signed_area == 0.0 {
            return;
        }

        let order = if signed_area > 0.0 {
            [0, 1, 2]
        } else {
            [0, 2, 1]
        };
        let [a, b, c] = order.map(|i| v[i]);

        let area = signed_area.abs();

        // bounding box
        let min_x = a[0].min(b[0]).min(c[0]).floor().max(0.0) as usize;
        let min_y = a[1].min(b[1]).min(c[1]).floor().max(0.0) as usize;
        let max_x = (a[0].max(b[0]).max(c[0]).ceil().max(0.0) as usize).min(self.width);
        let max_y = (a[1].max(b[1]).max(c[1]).ceil().max(0.0) as usize).min(self.height);

        for j in min_y..max_y {
            for i in min_x..max_x {
                let p = [i as f32 + 0.5, j as f32 + 0.5];

                let w0 = edge(b, c, p);
                let w1 = edge(c, a, p);
                let w2 = edge(a, b, p);

                if covers(b, c, w0) && covers(c, a, w1) && covers(a, b, w2) {
                    let mut weights = [0.0; 3];
                    weights[order[0]] = w0 / area;
                    weights[order[1]] = w1 / area;
                    weights[order[2]] = w2 / area;
                    let index = j * self.width + i;
                    self.buf[index] = blend(self.buf[index], shade(weights));
                }
            }
        }
    }
}

/// interpolate values between v and w.
fn lerp<const N: usize>(v: &[[f32; N]], w: [f32; 3]) -> [f32; N] {
    std::array::from_fn(|i| v[0][i] * w[0] + v[1][i] * w[1] + v[2][i] * w[2])
}

impl Graphics for Canvas<'_> {
    type Texture = Texture;

    fn clear_color(&mut self, color: [f32; 4]) {
        self.buf.fill(to_argb(color))
    }

    fn clear_stencil(&mut self, _: u8) {
        // we don't use a stencil buffer in emacs canvases.
    }

    fn tri_list<F>(&mut self, ds: &graphics::DrawState, color: &[f32; 4], mut f: F)
    where
        F: FnMut(&mut dyn FnMut(&[[f32; 2]])),
    {
        f(&mut |v| {
            for t in v.chunks_exact(3) {
                self.triangle(ds, t, |_| *color);
            }
        });
    }

    fn tri_list_c<F>(&mut self, ds: &graphics::DrawState, mut f: F)
    where
        F: FnMut(&mut dyn FnMut(&[[f32; 2]], &[[f32; 4]])),
    {
        f(&mut |v, c| {
            for (t, col) in v.chunks_exact(3).zip(c.chunks_exact(3)) {
                self.triangle(ds, t, |w| lerp(col, w));
            }
        });
    }

    fn tri_list_uv<F>(&mut self, ds: &DrawState, color: &[f32; 4], tex: &Texture, mut f: F)
    where
        F: FnMut(&mut dyn FnMut(&[[f32; 2]], &[[f32; 2]])),
    {
        f(&mut |v, uv| {
            for (t, uv) in v.chunks_exact(3).zip(uv.chunks_exact(3)) {
                self.triangle(ds, t, |w| {
                    let [u, v] = lerp(uv, w);
                    mul(tex.sample(u, v), *color)
                });
            }
        });
    }

    fn tri_list_uv_c<F>(&mut self, ds: &DrawState, tex: &Texture, mut f: F)
    where
        F: FnMut(&mut dyn FnMut(&[[f32; 2]], &[[f32; 2]], &[[f32; 4]])),
    {
        f(&mut |v, uv, c| {
            for ((t, uv), c) in v
                .chunks_exact(3)
                .zip(uv.chunks_exact(3))
                .zip(c.chunks_exact(3))
            {
                self.triangle(ds, t, |w| {
                    let [u, v] = lerp(uv, w);
                    mul(tex.sample(u, v), lerp(c, w))
                });
            }
        });
    }
}

fn to_argb([r, g, b, a]: [f32; 4]) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(a) << 24) | (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

fn from_argb(c: u32) -> [f32; 4] {
    let channel = |shift: u32| ((c >> shift) & 0xff) as f32 / 255.0;
    [channel(16), channel(8), channel(0), channel(24)] // r, g, b, a
}
