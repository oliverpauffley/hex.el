use graphics::{DrawState, Graphics, ImageSize};
use texture::{CreateTexture, Format, TextureOp, TextureSettings, UpdateTexture};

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

impl TextureOp<()> for Texture {
    type Error = String;
}

impl CreateTexture<()> for Texture {
    fn create<S: Into<[u32; 2]>>(
        _factory: &mut (),
        _format: Format,
        memory: &[u8],
        size: S,
        _settings: &TextureSettings,
    ) -> Result<Self, String> {
        let [width, height] = size.into();
        Ok(Texture {
            width,
            height,
            rgba: memory.to_vec(),
        })
    }
}

impl UpdateTexture<()> for Texture {
    fn update<O, S>(
        &mut self,
        _factory: &mut (),
        _format: Format,
        memory: &[u8],
        offset: O,
        size: S,
    ) -> Result<(), String>
    where
        O: Into<[u32; 2]>,
        S: Into<[u32; 2]>,
    {
        let [x, y] = offset.into();
        let [w, h] = size.into();
        if x + w > self.width || y + h > self.height {
            return Err("update out of bounds".into());
        }

        let row = w as usize * 4;
        for i in 0..h as usize {
            let src = i * row;
            let dst = ((y as usize + i) * self.width as usize + x as usize) * 4;
            self.rgba[dst..dst + row].copy_from_slice(&memory[src..src + row]);
        }
        Ok(())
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
pub struct Canvas<'a> {
    pub buf: &'a mut [u32],
    pub width: usize,
    pub height: usize,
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

/// interpolate values between v and w.
fn lerp<const N: usize>(v: &[[f32; N]], w: [f32; 3]) -> [f32; N] {
    std::array::from_fn(|i| v[0][i] * w[0] + v[1][i] * w[1] + v[2][i] * w[2])
}

pub fn to_argb([r, g, b, a]: [f32; 4]) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    (byte(a) << 24) | (byte(r) << 16) | (byte(g) << 8) | byte(b)
}

pub fn from_argb(c: u32) -> [f32; 4] {
    let channel = |shift: u32| ((c >> shift) & 0xff) as f32 / 255.0;
    [channel(16), channel(8), channel(0), channel(24)] // r, g, b, a
}
