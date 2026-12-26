//! Resampling: a picture made smaller (or larger) with a Lanczos filter of
//! three lobes, one direction at a time, in linear light with the colour
//! weighted by its alpha.
//!
//! Each output pixel is a weighted average of the input pixels under the
//! filter, which is stretched by the scale when making smaller so that every
//! input pixel counts. Averaging the sRGB numbers themselves would darken
//! (a black and white checkerboard would become 50% sRGB, which is 21%
//! light); averaging colour that is not weighted by alpha would let the
//! colour of transparent pixels bleed into the visible ones.

use crate::Image;

/// The filter's half width, in input pixels at scale 1.
const LOBES: f64 = 3.0;

/// The sRGB number of each 8-bit value as linear light, 0 to 1.
fn to_linear_table() -> [f32; 256] {
    let mut table = [0.0; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let c = i as f64 / 255.0;
        *slot = if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } as f32;
    }
    table
}

/// Linear light, 0 to 1, as the nearest 8-bit sRGB value.
fn to_srgb(linear: f32) -> u8 {
    let l = linear.clamp(0.0, 1.0) as f64;
    let c = if l <= 0.003_130_8 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
    (c * 255.0).round().clamp(0.0, 255.0) as u8
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        1.0
    } else {
        let px = std::f64::consts::PI * x;
        px.sin() / px
    }
}

fn lanczos(x: f64) -> f64 {
    if x.abs() < LOBES { sinc(x) * sinc(x / LOBES) } else { 0.0 }
}

/// For each output position along one direction, the first input position
/// it reads and the weights of the input positions from there, summing to 1.
struct Taps {
    first: Vec<usize>,
    weights: Vec<Vec<f32>>,
}

fn taps(from: u32, to: u32) -> Taps {
    let scale = to as f64 / from as f64;
    // Making smaller stretches the filter over more input pixels.
    let stretch = if scale < 1.0 { 1.0 / scale } else { 1.0 };
    let reach = LOBES * stretch;
    let mut first = Vec::with_capacity(to as usize);
    let mut weights = Vec::with_capacity(to as usize);
    for out in 0..to {
        // The centre of the output pixel, in input pixel coordinates.
        let centre = (out as f64 + 0.5) / scale;
        let lo = ((centre - reach).floor().max(0.0)) as usize;
        let hi = ((centre + reach).ceil() as usize).min(from as usize);
        let mut row: Vec<f64> = (lo..hi).map(|i| lanczos((i as f64 + 0.5 - centre) / stretch)).collect();
        let sum: f64 = row.iter().sum();
        if sum.abs() < 1e-12 {
            // Cannot happen for a filter wider than a pixel; be safe anyway.
            row = vec![0.0; hi - lo];
            let nearest = (centre.floor() as usize).clamp(lo, hi - 1);
            row[nearest - lo] = 1.0;
        } else {
            for w in &mut row {
                *w /= sum;
            }
        }
        first.push(lo);
        weights.push(row.into_iter().map(|w| w as f32).collect());
    }
    Taps { first, weights }
}

/// `image` resampled to `width` × `height`, with its ICC profile kept.
/// The same size gives the same picture. `None` if the new size is 0 or
/// over `MAX_PIXELS`.
pub fn resize(image: &Image, width: u32, height: u32) -> Option<Image> {
    crate::check_size(width, height).ok()?;
    if width == image.width() && height == image.height() {
        return Some(image.clone());
    }
    let (w, h) = (image.width() as usize, image.height() as usize);
    let (nw, nh) = (width as usize, height as usize);
    let max_px = crate::MAX_PIXELS as usize;
    let horiz_first = nw.checked_mul(h).filter(|&px| px <= max_px);
    let vert_first = w.checked_mul(nh).filter(|&px| px <= max_px);
    let do_horiz_first = match (horiz_first, vert_first) {
        (Some(a), Some(b)) => a <= b,
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => return None,
    };
    let table = to_linear_table();
    // Linear light, colour multiplied by alpha, four floats a pixel.
    let light_len = w.checked_mul(h)?.checked_mul(4)?;
    let mut light = Vec::with_capacity(light_len);
    for p in image.pixels().chunks_exact(4) {
        let a = p[3] as f32 / 255.0;
        light.extend_from_slice(&[table[p[0] as usize] * a, table[p[1] as usize] * a, table[p[2] as usize] * a, a]);
    }
    let across = taps(image.width(), width);
    let down = taps(image.height(), height);
    let mut pixels = vec![0u8; nw.checked_mul(nh)?.checked_mul(4)?];
    let write_pixel = |out: &mut [u8], sum: [f32; 4]| {
        // The filter's negative lobes can overshoot: alpha stays in 0..1
        // and colour in 0..alpha.
        let a = sum[3].clamp(0.0, 1.0);
        let alpha = (a * 255.0).round() as u8;
        if alpha == 0 {
            out.copy_from_slice(&[0, 0, 0, 0]);
            return;
        }
        for c in 0..3 {
            out[c] = to_srgb(sum[c].clamp(0.0, a) / a);
        }
        out[3] = alpha;
    };
    if do_horiz_first {
        let mut mid = vec![0f32; nw.checked_mul(h)?.checked_mul(4)?];
        for y in 0..h {
            let row = &light[y * w * 4..(y + 1) * w * 4];
            for x in 0..nw {
                let mut sum = [0f32; 4];
                for (k, weight) in across.weights[x].iter().enumerate() {
                    let at = (across.first[x] + k) * 4;
                    for c in 0..4 {
                        sum[c] += row[at + c] * weight;
                    }
                }
                mid[(y * nw + x) * 4..(y * nw + x) * 4 + 4].copy_from_slice(&sum);
            }
        }
        for y in 0..nh {
            for x in 0..nw {
                let mut sum = [0f32; 4];
                for (k, weight) in down.weights[y].iter().enumerate() {
                    let at = ((down.first[y] + k) * nw + x) * 4;
                    for c in 0..4 {
                        sum[c] += mid[at + c] * weight;
                    }
                }
                write_pixel(&mut pixels[(y * nw + x) * 4..(y * nw + x) * 4 + 4], sum);
            }
        }
    } else {
        let mut mid = vec![0f32; w.checked_mul(nh)?.checked_mul(4)?];
        for y in 0..nh {
            for x in 0..w {
                let mut sum = [0f32; 4];
                for (k, weight) in down.weights[y].iter().enumerate() {
                    let at = ((down.first[y] + k) * w + x) * 4;
                    for c in 0..4 {
                        sum[c] += light[at + c] * weight;
                    }
                }
                mid[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&sum);
            }
        }
        for y in 0..nh {
            let row = &mid[y * w * 4..(y + 1) * w * 4];
            for x in 0..nw {
                let mut sum = [0f32; 4];
                for (k, weight) in across.weights[x].iter().enumerate() {
                    let at = (across.first[x] + k) * 4;
                    for c in 0..4 {
                        sum[c] += row[at + c] * weight;
                    }
                }
                write_pixel(&mut pixels[(y * nw + x) * 4..(y * nw + x) * 4 + 4], sum);
            }
        }
    }
    Image::new(width, height, pixels).map(|resized| resized.with_icc(image.icc().map(<[u8]>::to_vec)))
}

/// The height that keeps `image`'s shape at `width`: rounded, at least 1.
pub fn height_for(image: &Image, width: u32) -> u32 {
    let h = (image.height() as u64 * width as u64 + image.width() as u64 / 2) / image.width() as u64;
    h.clamp(1, u32::MAX as u64) as u32
}
