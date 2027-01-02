//! From decoded component planes to RGBA pixels: chroma brought back up to
//! full size, YCbCr turned into RGB, and the picture turned upright as its
//! EXIF orientation says.
//!
//! Upsampling follows libjpeg-turbo with its default "fancy" upsampling, so
//! the result matches Pillow's: a plane at half width, half height or both
//! is upsampled by the triangle filter (each new sample is ¾ of the nearest
//! old one and ¼ of the next, with libjpeg's rounding); every other ratio
//! (4:1:1, a quarter height, ...) repeats each sample.

/// The samples of one component after the inverse DCT.
pub(super) struct Plane {
    /// The samples, row by row, `stride` apart, padded to whole blocks.
    pub(super) data: Vec<u8>,
    pub(super) stride: usize,
    /// The samples that are part of the picture, across and down.
    pub(super) width: usize,
    pub(super) height: usize,
    /// How many pixels across and down each sample covers.
    pub(super) h_ratio: usize,
    pub(super) v_ratio: usize,
}

/// How a plane is brought up to the picture's size.
#[derive(Clone, Copy)]
enum Method {
    Full,
    /// Twice across, by the triangle filter.
    Across,
    /// Twice down, by the triangle filter.
    Down,
    /// Twice both ways, by the triangle filter.
    Both,
    /// Each sample repeated.
    Repeat,
}

impl Plane {
    /// The method libjpeg-turbo picks for this plane (`jinit_upsampler`):
    /// the triangle filter needs more than two samples across, except
    /// when only doubling the rows.
    fn method(&self) -> Method {
        match (self.h_ratio, self.v_ratio) {
            (1, 1) => Method::Full,
            (2, 1) if self.width > 2 => Method::Across,
            (1, 2) => Method::Down,
            (2, 2) if self.width > 2 => Method::Both,
            _ => Method::Repeat,
        }
    }

    /// The samples of row `y` that are part of the picture.
    fn row(&self, y: usize) -> &[u8] {
        &self.data[y * self.stride..y * self.stride + self.width]
    }

    /// For output row `y` of a plane at half height: its nearest row, the
    /// next nearest (the edge row repeated past the edges), and whether
    /// `y` is the lower of the pair.
    fn near_and_far(&self, y: usize) -> (&[u8], &[u8], bool) {
        let (row, lower) = (y / 2, y % 2 == 1);
        let far = if lower { (row + 1).min(self.height - 1) } else { row.saturating_sub(1) };
        (self.row(row), self.row(far), lower)
    }

    /// Output row `y` of this plane at full size, into `out` (at least the
    /// picture's width, and for the triangle filter across, twice the
    /// plane's width).
    fn upsample_row(&self, method: Method, y: usize, out: &mut [u8]) {
        match method {
            Method::Full => out[..self.width].copy_from_slice(self.row(y)),
            Method::Across => across(self.row(y).iter().map(|&s| s as u32), out, 2, [1, 2]),
            Method::Down => {
                let (near, far, lower) = self.near_and_far(y);
                let bias = if lower { 2 } else { 1 };
                for ((slot, &n), &f) in out.iter_mut().zip(near).zip(far) {
                    *slot = ((3 * n as u32 + f as u32 + bias) >> 2) as u8;
                }
            }
            Method::Both => {
                let (near, far, _) = self.near_and_far(y);
                across(near.iter().zip(far).map(|(&n, &f)| 3 * n as u32 + f as u32), out, 4, [8, 7]);
            }
            Method::Repeat => {
                let row = &self.data[(y / self.v_ratio) * self.stride..];
                for (x, slot) in out.iter_mut().enumerate() {
                    *slot = row[x / self.h_ratio];
                }
            }
        }
    }
}

/// The triangle filter across: each pair of outputs is ¾ of its own value
/// and ¼ of its neighbour's (the edges repeat the edge value), divided by
/// `2^shift` with the rounding `bias` that libjpeg adds to the left and the
/// right output. The values are samples (`h2v1_fancy_upsample`: shift 2,
/// biases 1 and 2), or sums of a vertical filter, `3 × near + far`
/// (`h2v2_fancy_upsample`: shift 4, biases 8 and 7).
fn across(values: impl Iterator<Item = u32>, out: &mut [u8], shift: u32, bias: [u32; 2]) {
    let values: Vec<u32> = values.collect();
    let last = values.len() - 1;
    let pair = |before: u32, this: u32, after: u32| {
        [((3 * this + before + bias[0]) >> shift) as u8, ((3 * this + after + bias[1]) >> shift) as u8]
    };
    for (two, near) in out[2..].chunks_exact_mut(2).zip(values.windows(3)) {
        two.copy_from_slice(&pair(near[0], near[1], near[2]));
    }
    out[..2].copy_from_slice(&pair(values[0], values[0], values[1.min(last)]));
    out[2 * last..2 * last + 2].copy_from_slice(&pair(values[last.saturating_sub(1)], values[last], values[last]));
}

/// The RGBA pixels of a `width` × `height` picture from its planes: one
/// (grey), or three that are YCbCr, or RGB when `rgb`.
pub(super) fn to_rgba(planes: &[Plane], width: usize, height: usize, rgb: bool) -> Vec<u8> {
    let methods: Vec<Method> = planes.iter().map(Plane::method).collect();
    let mut rows: Vec<Vec<u8>> = planes.iter().map(|p| vec![0u8; (p.width * p.h_ratio).max(width)]).collect();
    let mut pixels = vec![0u8; width * height * 4];
    for (y, line) in pixels.chunks_exact_mut(width * 4).enumerate() {
        for ((plane, &method), row) in planes.iter().zip(&methods).zip(rows.iter_mut()) {
            plane.upsample_row(method, y, row);
        }
        let line = line.chunks_exact_mut(4);
        match rows.as_slice() {
            [grey] => {
                for (px, &v) in line.zip(grey) {
                    px.copy_from_slice(&[v, v, v, 255]);
                }
            }
            [a, b, c] => {
                for (((px, &a), &b), &c) in line.zip(a).zip(b).zip(c) {
                    let [r, g, b] = if rgb { [a, b, c] } else { ycc_to_rgb(a, b, c) };
                    px.copy_from_slice(&[r, g, b, 255]);
                }
            }
            _ => {}
        }
    }
    pixels
}

/// One YCbCr pixel as RGB, by the JFIF formulas in libjpeg's fixed point
/// (16 bits after the point, `jdcolor.c`), so the rounding is the same.
fn ycc_to_rgb(y: u8, cb: u8, cr: u8) -> [u8; 3] {
    const HALF: i32 = 1 << 15;
    let (y, cb, cr) = (y as i32, cb as i32 - 128, cr as i32 - 128);
    let r = y + ((91_881 * cr + HALF) >> 16);
    let g = y + ((-22_554 * cb + HALF - 46_802 * cr) >> 16);
    let b = y + ((116_130 * cb + HALF) >> 16);
    [r, g, b].map(|v| v.clamp(0, 255) as u8)
}

/// The picture turned upright as EXIF `orientation` 2 to 8 says (1 and
/// anything else leave it as it is): its new width, height and pixels.
/// Each output pixel at `(x, y)` is taken from the input pixel the
/// orientation maps it to.
pub(super) fn orient(pixels: Vec<u8>, width: usize, height: usize, orientation: u8) -> (usize, usize, Vec<u8>) {
    if !(2..=8).contains(&orientation) {
        return (width, height, pixels);
    }
    let (w, h) = (width, height);
    let (out_w, out_h) = if orientation >= 5 { (h, w) } else { (w, h) };
    let source = |x: usize, y: usize| -> (usize, usize) {
        match orientation {
            2 => (w - 1 - x, y),
            3 => (w - 1 - x, h - 1 - y),
            4 => (x, h - 1 - y),
            5 => (y, x),
            6 => (y, h - 1 - x),
            7 => (w - 1 - y, h - 1 - x),
            _ => (w - 1 - y, x),
        }
    };
    let mut out = vec![0u8; pixels.len()];
    for y in 0..out_h {
        for x in 0..out_w {
            let (sx, sy) = source(x, y);
            let from = (sy * w + sx) * 4;
            out[(y * out_w + x) * 4..][..4].copy_from_slice(&pixels[from..from + 4]);
        }
    }
    (out_w, out_h, out)
}
