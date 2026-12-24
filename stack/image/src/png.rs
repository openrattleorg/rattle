//! PNG (ISO/IEC 15948, the W3C's third edition): reading every colour type,
//! bit depth and interlacing, and writing the smallest layout that keeps
//! every pixel.
//!
//! Reading checks each chunk's CRC-32 and the zlib stream's Adler-32, and
//! gives 8-bit RGBA: 16-bit samples are rounded to the nearest 8-bit value,
//! samples of 1, 2 and 4 bits are scaled to the full range, and `tRNS`
//! gives alpha. An `iCCP` profile is kept with the picture.
//!
//! Not read, and `Unsupported`, so that a caller leaves the file as it is
//! rather than change how it looks: an animated PNG (`acTL`), whose frames
//! after the first would be lost; a colour space other than sRGB that is
//! given by `gAMA`, `cHRM` or `cICP` without an `sRGB` or `iCCP` chunk that
//! a browser would take first; and a critical chunk of a kind not listed in
//! the standard.
//!
//! Writing picks, for each picture, grey or colour, with alpha or without,
//! and a palette of the fewest bits when the picture has at most 256
//! different pixels, whichever comes out smaller; rows of 8 or more bits a
//! pixel are filtered with the filter whose output has the least sum of
//! absolute values, as libpng does. The ICC profile, if any, goes in an
//! `iCCP` chunk. The same picture always gives the same bytes.

use std::collections::HashMap;

use crate::{Error, Image};

/// The eight bytes every PNG file starts with.
pub const SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// The longest chunk the standard allows: 2^31 - 1 bytes.
const MAX_CHUNK: usize = 0x7FFF_FFFF;

/// The most bytes an ICC profile may take once inflated: far more than any
/// real profile, small enough that a crafted one cannot fill the memory.
const MAX_PROFILE: usize = 16 << 20;

/// sRGB's gamma as `gAMA` writes it (1/2.2 × 100000), and how far a value
/// may be from it and still be taken as sRGB: PNG encoders round it
/// differently.
const SRGB_GAMMA: u32 = 45_455;
const GAMMA_SLACK: u32 = 1_000;

/// sRGB's white point and primaries as `cHRM` writes them (× 100000): white
/// x, y, then red, green and blue x, y; and how far each may be.
const SRGB_CHROMA: [u32; 8] = [31_270, 32_900, 64_000, 33_000, 30_000, 60_000, 15_000, 6_000];
const CHROMA_SLACK: u32 = 1_000;

/// Where each of the seven passes of Adam7 interlacing starts, across and
/// down, and its step each way.
const ADAM7: [(usize, usize, usize, usize); 7] =
    [(0, 0, 8, 8), (4, 0, 8, 8), (0, 4, 4, 8), (2, 0, 4, 4), (0, 2, 2, 4), (1, 0, 2, 2), (0, 1, 1, 2)];

/// The colour types of `IHDR`.
const GREY: u8 = 0;
const RGB: u8 = 2;
const PALETTE: u8 = 3;
const GREY_ALPHA: u8 = 4;
const RGBA: u8 = 6;

/// What `IHDR` says.
#[derive(Clone, Copy, Debug)]
struct Header {
    width: usize,
    height: usize,
    depth: u8,
    colour: u8,
    interlaced: bool,
}

impl Header {
    /// Samples in each pixel.
    fn channels(&self) -> usize {
        match self.colour {
            GREY | PALETTE => 1,
            GREY_ALPHA => 2,
            RGB => 3,
            _ => 4,
        }
    }

    /// Bits in each pixel.
    fn bits(&self) -> usize {
        self.channels() * self.depth as usize
    }

    /// Bytes in a row of `width` pixels, not counting its filter byte.
    fn row_bytes(&self, width: usize) -> usize {
        (width * self.bits()).div_ceil(8)
    }

    /// How far back the filters look: the bytes of one pixel, at least 1.
    fn step(&self) -> usize {
        self.bits().div_ceil(8)
    }

    /// The width and height of each pass: one pass, or Adam7's seven.
    fn passes(&self) -> Vec<(usize, usize, usize, usize, usize, usize)> {
        if !self.interlaced {
            return vec![(0, 0, 1, 1, self.width, self.height)];
        }
        ADAM7
            .iter()
            .map(|&(x0, y0, dx, dy)| {
                let w = if self.width > x0 { (self.width - x0).div_ceil(dx) } else { 0 };
                let h = if self.height > y0 { (self.height - y0).div_ceil(dy) } else { 0 };
                (x0, y0, dx, dy, w, h)
            })
            .collect()
    }
}

/// The chunks that say how the picture's colours are meant.
#[derive(Default)]
struct Colour {
    srgb: bool,
    icc: Option<Vec<u8>>,
    gamma: Option<u32>,
    chroma: Option<[u32; 8]>,
}

impl Colour {
    /// Whether a browser would show the picture as sRGB, or as its ICC
    /// profile says: `iCCP` and `sRGB` come before `gAMA` and `cHRM`.
    fn check(&self) -> Result<(), Error> {
        if self.srgb || self.icc.is_some() {
            return Ok(());
        }
        if self.gamma.is_some_and(|g| g.abs_diff(SRGB_GAMMA) > GAMMA_SLACK) {
            return Err(Error::Unsupported("a gamma other than sRGB's, with no sRGB or iCCP chunk"));
        }
        if self.chroma.is_some_and(|c| c.iter().zip(SRGB_CHROMA).any(|(a, b)| a.abs_diff(b) > CHROMA_SLACK)) {
            return Err(Error::Unsupported("primaries other than sRGB's, with no sRGB or iCCP chunk"));
        }
        Ok(())
    }
}

fn be32(bytes: &[u8]) -> u32 {
    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn zlib_error(error: compress::Error) -> Error {
    match error {
        compress::Error::Truncated => Error::Truncated,
        compress::Error::Check => Error::Check,
        compress::Error::TooLarge => Error::Invalid("more pixel data than the picture holds"),
        _ => Error::Invalid("a damaged zlib stream"),
    }
}

/// The chunks of a file after its signature: each one's type and data, up
/// to and with `IEND`. Bytes after `IEND` are left, as libpng leaves them.
fn chunks(bytes: &[u8]) -> Result<Vec<([u8; 4], &[u8])>, Error> {
    let mut out = Vec::new();
    let mut pos = SIGNATURE.len();
    loop {
        let head = bytes.get(pos..pos + 8).ok_or(Error::Truncated)?;
        let len = be32(head) as usize;
        if len > MAX_CHUNK {
            return Err(Error::Invalid("a chunk longer than 2^31 - 1 bytes"));
        }
        let kind = [head[4], head[5], head[6], head[7]];
        if !kind.iter().all(u8::is_ascii_alphabetic) {
            return Err(Error::Invalid("a chunk type that is not four letters"));
        }
        let data = bytes.get(pos + 8..pos + 8 + len).ok_or(Error::Truncated)?;
        let crc = bytes.get(pos + 8 + len..pos + 12 + len).ok_or(Error::Truncated)?;
        if be32(crc) != compress::crc32::update(compress::crc32(&kind), data) {
            return Err(Error::Check);
        }
        out.push((kind, data));
        pos += 12 + len;
        if &kind == b"IEND" {
            return Ok(out);
        }
    }
}

fn header(data: &[u8]) -> Result<Header, Error> {
    if data.len() != 13 {
        return Err(Error::Invalid("an IHDR chunk that is not 13 bytes"));
    }
    let (width, height) = (be32(&data[0..4]), be32(&data[4..8]));
    if width > MAX_CHUNK as u32 || height > MAX_CHUNK as u32 {
        return Err(Error::Invalid("a width or height over 2^31 - 1"));
    }
    crate::check_size(width, height)?;
    let (depth, colour) = (data[8], data[9]);
    let allowed: &[u8] = match colour {
        GREY => &[1, 2, 4, 8, 16],
        PALETTE => &[1, 2, 4, 8],
        RGB | GREY_ALPHA | RGBA => &[8, 16],
        _ => return Err(Error::Invalid("a colour type that is not 0, 2, 3, 4 or 6")),
    };
    if !allowed.contains(&depth) {
        return Err(Error::Invalid("a bit depth its colour type does not allow"));
    }
    if data[10] != 0 || data[11] != 0 || data[12] > 1 {
        return Err(Error::Invalid("a compression, filter or interlace method that is not defined"));
    }
    Ok(Header { width: width as usize, height: height as usize, depth, colour, interlaced: data[12] == 1 })
}

/// The bytes of an `iCCP` chunk's profile: a name of 1 to 79 bytes, a zero,
/// method 0, then the profile as a zlib stream.
fn profile(data: &[u8]) -> Result<Vec<u8>, Error> {
    let end = data.iter().position(|&b| b == 0).ok_or(Error::Invalid("an iCCP chunk with no end to its name"))?;
    if end == 0 || end > 79 || data.get(end + 1) != Some(&0) {
        return Err(Error::Invalid("an iCCP chunk with a bad name or method"));
    }
    compress::unzlib(&data[end + 2..], MAX_PROFILE).map_err(|e| match e {
        compress::Error::TooLarge => Error::Unsupported("an ICC profile over 16 MiB"),
        e => zlib_error(e),
    })
}

/// The picture in `bytes`, a PNG file.
pub fn decode(bytes: &[u8]) -> Result<Image, Error> {
    if !bytes.starts_with(SIGNATURE) {
        return Err(Error::Invalid("no PNG signature"));
    }
    let chunks = chunks(bytes)?;
    let Some((b"IHDR", first)) = chunks.first().map(|(k, d)| (k, *d)) else {
        return Err(Error::Invalid("a first chunk that is not IHDR"));
    };
    let head = header(first)?;
    let mut colour = Colour::default();
    let mut palette: Option<&[u8]> = None;
    let mut transparency: Option<&[u8]> = None;
    let mut idat = Vec::new();
    // 0: before IDAT, 1: in the IDAT chunks, 2: after them.
    let mut stage = 0;
    for (kind, data) in &chunks[1..] {
        if stage == 1 && kind != b"IDAT" {
            stage = 2;
        }
        let before_idat = |what| if stage == 0 { Ok(()) } else { Err(Error::Invalid(what)) };
        match kind {
            b"IHDR" => return Err(Error::Invalid("a second IHDR chunk")),
            b"IDAT" => {
                if stage == 2 {
                    return Err(Error::Invalid("IDAT chunks that are not consecutive"));
                }
                stage = 1;
                idat.extend_from_slice(data);
            }
            b"IEND" => {}
            b"PLTE" => {
                before_idat("a PLTE chunk after IDAT")?;
                if palette.is_some() || data.is_empty() || data.len() % 3 != 0 || data.len() > 256 * 3 {
                    return Err(Error::Invalid("a PLTE chunk that is repeated, empty, or not whole entries"));
                }
                if matches!(head.colour, GREY | GREY_ALPHA) {
                    return Err(Error::Invalid("a PLTE chunk in a grey picture"));
                }
                palette = Some(data);
            }
            b"tRNS" => {
                before_idat("a tRNS chunk after IDAT")?;
                let fits = match head.colour {
                    GREY => data.len() == 2,
                    RGB => data.len() == 6,
                    PALETTE => palette.is_some_and(|p| data.len() <= p.len() / 3),
                    _ => false,
                };
                if !fits || transparency.is_some() {
                    return Err(Error::Invalid("a tRNS chunk that does not fit the colour type"));
                }
                transparency = Some(data);
            }
            b"iCCP" => {
                before_idat("an iCCP chunk after IDAT")?;
                if colour.icc.is_some() || colour.srgb {
                    return Err(Error::Invalid("duplicate iCCP chunk or iCCP with sRGB"));
                }
                colour.icc = Some(profile(data)?);
            }
            b"sRGB" => {
                before_idat("an sRGB chunk after IDAT")?;
                if colour.srgb || colour.icc.is_some() {
                    return Err(Error::Invalid("duplicate sRGB chunk or sRGB with iCCP"));
                }
                colour.srgb = true;
            }
            b"gAMA" if data.len() == 4 => {
                before_idat("a gAMA chunk after IDAT")?;
                if colour.gamma.is_some() {
                    return Err(Error::Invalid("duplicate gAMA chunk"));
                }
                colour.gamma = Some(be32(data));
            }
            b"cHRM" if data.len() == 32 => {
                before_idat("a cHRM chunk after IDAT")?;
                if colour.chroma.is_some() {
                    return Err(Error::Invalid("duplicate cHRM chunk"));
                }
                let mut c = [0u32; 8];
                for (i, v) in c.iter_mut().enumerate() {
                    *v = be32(&data[i * 4..]);
                }
                colour.chroma = Some(c);
            }
            b"cICP" => {
                before_idat("a cICP chunk after IDAT")?;
                // sRGB: BT.709 primaries, the sRGB transfer, RGB, full range.
                if *data != [1, 13, 0, 1] {
                    return Err(Error::Unsupported("a cICP colour space other than sRGB"));
                }
            }
            b"acTL" => return Err(Error::Unsupported("an animated PNG")),
            kind if kind[0].is_ascii_uppercase() => {
                return Err(Error::Unsupported("a critical chunk that is not read here"));
            }
            _ => {}
        }
    }
    if idat.is_empty() {
        return Err(Error::Invalid("no IDAT chunk"));
    }
    if head.colour == PALETTE && palette.is_none() {
        return Err(Error::Invalid("a palette picture with no PLTE chunk"));
    }
    colour.check()?;
    let passes = head.passes();
    let expected: usize = passes.iter().filter(|p| p.4 > 0).map(|p| p.5 * (1 + head.row_bytes(p.4))).sum();
    let raw = compress::unzlib(&idat, expected).map_err(zlib_error)?;
    if raw.len() != expected {
        return Err(Error::Invalid("less pixel data than the picture holds"));
    }
    let mut pixels = vec![0u8; head.width * head.height * 4];
    let mut at = 0;
    for (x0, y0, dx, dy, w, h) in passes {
        if w == 0 || h == 0 {
            continue;
        }
        let len = head.row_bytes(w);
        let rows = unfilter(&raw[at..at + h * (len + 1)], len, head.step())?;
        at += h * (len + 1);
        for (row_index, row) in rows.chunks_exact(len).enumerate() {
            let y = y0 + row_index * dy;
            for i in 0..w {
                let x = x0 + i * dx;
                let out = &mut pixels[(y * head.width + x) * 4..][..4];
                out.copy_from_slice(&pixel(&head, row, i, palette, transparency)?);
            }
        }
    }
    let image = Image::new(head.width as u32, head.height as u32, pixels).ok_or(Error::TooLarge)?;
    Ok(image.with_icc(colour.icc))
}

/// The rows of one pass with their filters undone: `data` is each row's
/// filter type byte and then `len` bytes.
fn unfilter(data: &[u8], len: usize, step: usize) -> Result<Vec<u8>, Error> {
    let mut out: Vec<u8> = Vec::with_capacity(data.len() / (len + 1) * len);
    for (r, row) in data.chunks_exact(len + 1).enumerate() {
        let start = out.len();
        let (kind, row) = (row[0], &row[1..]);
        for (i, &byte) in row.iter().enumerate() {
            let left = if i >= step { out[start + i - step] } else { 0 };
            let up = if r > 0 { out[start - len + i] } else { 0 };
            let corner = if r > 0 && i >= step { out[start - len + i - step] } else { 0 };
            let guess = match kind {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((left as u16 + up as u16) / 2) as u8,
                4 => paeth(left, up, corner),
                _ => return Err(Error::Invalid("a filter type that is not 0 to 4")),
            };
            out.push(byte.wrapping_add(guess));
        }
    }
    Ok(out)
}

/// The Paeth predictor (PNG section 9.4): of left, up and corner, the one
/// nearest to left + up - corner, in that order on a tie.
pub(crate) fn paeth(left: u8, up: u8, corner: u8) -> u8 {
    let p = left as i16 + up as i16 - corner as i16;
    let (pa, pb, pc) = ((p - left as i16).abs(), (p - up as i16).abs(), (p - corner as i16).abs());
    if pa <= pb && pa <= pc {
        left
    } else if pb <= pc {
        up
    } else {
        corner
    }
}

/// Sample `n` of a row whose samples are `depth` bits each, as written.
fn sample(row: &[u8], n: usize, depth: u8) -> u16 {
    match depth {
        16 => u16::from_be_bytes([row[n * 2], row[n * 2 + 1]]),
        8 => row[n] as u16,
        _ => {
            let bit = n * depth as usize;
            let shift = 8 - depth as usize - bit % 8;
            ((row[bit / 8] >> shift) & ((1 << depth) - 1)) as u16
        }
    }
}

/// A sample of `depth` bits as the nearest 8-bit value.
fn to_8(value: u16, depth: u8) -> u8 {
    match depth {
        16 => ((value as u32 * 255 + 32_767) / 65_535) as u8,
        8 => value as u8,
        _ => (value as u32 * 255 / ((1 << depth) - 1)) as u8,
    }
}

/// Pixel `i` of a row as RGBA.
fn pixel(head: &Header, row: &[u8], i: usize, palette: Option<&[u8]>, trns: Option<&[u8]>) -> Result<[u8; 4], Error> {
    let d = head.depth;
    let c = head.channels();
    let s = |k: usize| sample(row, i * c + k, d);
    // The colour tRNS makes transparent, as written, at the picture's depth.
    let key = |k: usize| trns.map(|t| u16::from_be_bytes([t[k * 2], t[k * 2 + 1]]));
    Ok(match head.colour {
        GREY => {
            let v = s(0);
            let g = to_8(v, d);
            [g, g, g, if key(0) == Some(v) { 0 } else { 255 }]
        }
        RGB => {
            let (r, g, b) = (s(0), s(1), s(2));
            let clear = trns.is_some() && key(0) == Some(r) && key(1) == Some(g) && key(2) == Some(b);
            [to_8(r, d), to_8(g, d), to_8(b, d), if clear { 0 } else { 255 }]
        }
        PALETTE => {
            let index = s(0) as usize;
            let entry = palette
                .and_then(|p| p.get(index * 3..index * 3 + 3))
                .ok_or(Error::Invalid("a palette index past the end of the palette"))?;
            let alpha = trns.and_then(|t| t.get(index)).copied().unwrap_or(255);
            [entry[0], entry[1], entry[2], alpha]
        }
        GREY_ALPHA => {
            let g = to_8(s(0), d);
            [g, g, g, to_8(s(1), d)]
        }
        _ => [to_8(s(0), d), to_8(s(1), d), to_8(s(2), d), to_8(s(3), d)],
    })
}

/// One chunk: its length, type, data and CRC-32.
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&compress::crc32::update(compress::crc32(kind), data).to_be_bytes());
}

/// The rows of a picture laid out for one colour type and depth, and the
/// chunks that go with them.
struct Layout {
    colour: u8,
    depth: u8,
    /// Each row's bytes, without filter bytes.
    rows: Vec<Vec<u8>>,
    palette: Vec<u8>,
    transparency: Vec<u8>,
}

/// Grey or colour, with alpha only when some pixel needs it.
fn direct(image: &Image, grey: bool, opaque: bool) -> Layout {
    let colour = match (grey, opaque) {
        (true, true) => GREY,
        (true, false) => GREY_ALPHA,
        (false, true) => RGB,
        (false, false) => RGBA,
    };
    let rows = image
        .pixels()
        .chunks_exact(image.width() as usize * 4)
        .map(|row| {
            row.chunks_exact(4)
                .flat_map(|p| match colour {
                    GREY => p[..1].to_vec(),
                    GREY_ALPHA => vec![p[0], p[3]],
                    RGB => p[..3].to_vec(),
                    _ => p.to_vec(),
                })
                .collect()
        })
        .collect();
    Layout { colour, depth: 8, rows, palette: Vec::new(), transparency: Vec::new() }
}

/// A palette of the picture's pixels, if it has at most 256 different ones:
/// those with alpha first, so `tRNS` can stop after them, each group in the
/// order the pixels come in; and the fewest bits an index can take.
fn indexed(image: &Image) -> Option<Layout> {
    let mut seen: HashMap<[u8; 4], usize> = HashMap::new();
    let mut order: Vec<[u8; 4]> = Vec::new();
    for p in image.pixels().chunks_exact(4) {
        let p = [p[0], p[1], p[2], p[3]];
        if !seen.contains_key(&p) {
            if order.len() == 256 {
                return None;
            }
            seen.insert(p, order.len());
            order.push(p);
        }
    }
    order.sort_by_key(|p| p[3] == 255);
    let index: HashMap<[u8; 4], u8> = order.iter().enumerate().map(|(i, &p)| (p, i as u8)).collect();
    let depth = match order.len() {
        0..=2 => 1,
        3..=4 => 2,
        5..=16 => 4,
        _ => 8,
    };
    let per_byte = 8 / depth as usize;
    let rows = image
        .pixels()
        .chunks_exact(image.width() as usize * 4)
        .map(|row| {
            let mut bytes = vec![0u8; (image.width() as usize).div_ceil(per_byte)];
            for (x, p) in row.chunks_exact(4).enumerate() {
                let i = index[&[p[0], p[1], p[2], p[3]]];
                bytes[x / per_byte] |= i << (8 - depth as usize * (x % per_byte + 1));
            }
            bytes
        })
        .collect();
    let palette = order.iter().flat_map(|p| p[..3].to_vec()).collect();
    let transparency = order.iter().take_while(|p| p[3] != 255).map(|p| p[3]).collect();
    Some(Layout { colour: PALETTE, depth, rows, palette, transparency })
}

/// The filtered rows of a layout, each with its filter byte first. Rows of
/// less than a byte a pixel, and palettes, are not filtered (PNG section
/// 12.8); others take the filter whose output has the least sum of absolute
/// values, read as signed bytes.
fn filtered(layout: &Layout) -> Vec<u8> {
    let channels = match layout.colour {
        GREY | PALETTE => 1,
        GREY_ALPHA => 2,
        RGB => 3,
        _ => 4,
    };
    let step = (channels * layout.depth as usize).div_ceil(8);
    let filter = layout.colour != PALETTE && layout.depth >= 8;
    let mut out = Vec::new();
    let empty = vec![0u8; layout.rows.first().map_or(0, Vec::len)];
    for (r, row) in layout.rows.iter().enumerate() {
        if !filter {
            out.push(0);
            out.extend_from_slice(row);
            continue;
        }
        let up_row = if r > 0 { &layout.rows[r - 1] } else { &empty };
        let mut best: Option<(u64, u8, Vec<u8>)> = None;
        for kind in 0..=4u8 {
            let line: Vec<u8> = (0..row.len())
                .map(|i| {
                    let left = if i >= step { row[i - step] } else { 0 };
                    let corner = if i >= step { up_row[i - step] } else { 0 };
                    let guess = match kind {
                        0 => 0,
                        1 => left,
                        2 => up_row[i],
                        3 => ((left as u16 + up_row[i] as u16) / 2) as u8,
                        _ => paeth(left, up_row[i], corner),
                    };
                    row[i].wrapping_sub(guess)
                })
                .collect();
            let cost = line.iter().map(|&b| (b as i8).unsigned_abs() as u64).sum();
            if best.as_ref().is_none_or(|(c, _, _)| cost < *c) {
                best = Some((cost, kind, line));
            }
        }
        if let Some((_, kind, line)) = best {
            out.push(kind);
            out.extend_from_slice(&line);
        }
    }
    out
}

fn write(image: &Image, layout: &Layout) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    let mut head = Vec::with_capacity(13);
    head.extend_from_slice(&image.width().to_be_bytes());
    head.extend_from_slice(&image.height().to_be_bytes());
    head.extend_from_slice(&[layout.depth, layout.colour, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    if let Some(icc) = image.icc() {
        let mut data = b"ICC profile\0\0".to_vec();
        data.extend_from_slice(&compress::zlib(icc));
        chunk(&mut out, b"iCCP", &data);
    }
    if layout.colour == PALETTE {
        chunk(&mut out, b"PLTE", &layout.palette);
        if !layout.transparency.is_empty() {
            chunk(&mut out, b"tRNS", &layout.transparency);
        }
    }
    chunk(&mut out, b"IDAT", &compress::zlib(&filtered(layout)));
    chunk(&mut out, b"IEND", &[]);
    out
}

/// The bytes of a PNG file that reads back as exactly `image`: the smaller
/// of its direct layout and, when it has at most 256 different pixels, its
/// palette layout.
pub fn encode(image: &Image) -> Vec<u8> {
    let pixels = image.pixels().chunks_exact(4);
    let grey = pixels.clone().all(|p| p[0] == p[1] && p[1] == p[2]);
    let opaque = image.is_opaque();
    let plain = write(image, &direct(image, grey, opaque));
    match indexed(image).map(|layout| write(image, &layout)) {
        Some(palette) if palette.len() < plain.len() => palette,
        _ => plain,
    }
}

#[cfg(test)]
mod tests;
