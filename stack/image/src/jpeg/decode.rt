//! Reading a JPEG file: the markers and segments around the scans, the
//! frame and its components, and each scan's blocks, then the planes made
//! into pixels by `color`.
//!
//! A sequential scan turns each block into samples as soon as it is read,
//! since its coefficients are then final. A progressive file keeps every
//! coefficient until the end of the file, as each scan adds to them.

use super::color::{self, Plane};
use super::entropy::{self, Band, Bits, Huffman};
use super::meta::Meta;
use super::{ZIGZAG, dct};
use crate::{Error, Image, check_size};

/// The most scans a file may have. A real progressive file has about ten;
/// the limit stops a small file from making the reader pass over a large
/// picture again and again.
const MAX_SCANS: usize = 1000;
/// The most blocks one MCU of an interleaved scan may hold (B.2.3).
const MAX_MCU_BLOCKS: usize = 10;

/// One component of the frame: its sampling, and its samples or
/// coefficients so far.
struct Component {
    id: u8,
    /// Blocks across and down in each MCU of an interleaved scan.
    h: usize,
    v: usize,
    /// Which quantisation table the frame says it uses.
    table: usize,
    /// The table it was read with: the one with that number when the
    /// component's first scan began, as libjpeg takes it.
    quant: Option<[u16; 64]>,
    /// Blocks across and down, padded to whole MCUs.
    blocks_across: usize,
    blocks_down: usize,
    /// Samples across and down that are part of the picture.
    width: usize,
    height: usize,
    /// The samples (sequential), `blocks_across × 8` wide.
    plane: Vec<u8>,
    /// The coefficients of each block, row by row (progressive).
    coefs: Vec<[i16; 64]>,
}

/// The frame: the picture's size, how it is coded, and its components.
struct Frame {
    progressive: bool,
    width: usize,
    height: usize,
    mcus_across: usize,
    mcus_down: usize,
    components: Vec<Component>,
}

/// The tables the segments define, each by its number 0 to 3.
#[derive(Default)]
struct Tables {
    /// Quantisation tables, in natural order.
    quant: [Option<[u16; 64]>; 4],
    dc: [Option<Huffman>; 4],
    ac: [Option<Huffman>; 4],
    /// MCUs between restart markers, or 0 for none.
    restart_interval: usize,
}

/// What a scan sends of each block.
#[derive(Clone, Copy)]
enum Kind {
    Sequential,
    DcFirst,
    DcRefine,
    AcFirst,
    AcRefine,
}

/// The header of a scan: its components (by index into the frame) with
/// their DC and AC table numbers, what it sends, and the band and bit
/// position for a progressive scan.
struct Scan {
    components: Vec<(usize, usize, usize)>,
    kind: Kind,
    start: usize,
    end: usize,
    shift: u32,
}

/// The reader's place in the file and all it has learnt so far.
struct Decoder<'a> {
    data: &'a [u8],
    pos: usize,
    /// The last thing read was a scan, so bytes may need passing over to
    /// reach the next marker.
    after_scan: bool,
    tables: Tables,
    frame: Option<Frame>,
    meta: Meta,
    scans: usize,
    /// Bitplanes already decoded per (component, zigzag coefficient) for progressive scans.
    seen_bits: [[u16; 64]; 4],
}

/// The picture in `bytes`, a JPEG file.
pub(super) fn decode(bytes: &[u8]) -> Result<Image, Error> {
    if bytes.len() < 2 {
        return Err(Error::Truncated);
    }
    if bytes[..2] != [0xFF, 0xD8] {
        return Err(Error::Invalid("no SOI marker"));
    }
    let mut decoder = Decoder {
        data: bytes,
        pos: 2,
        after_scan: false,
        tables: Tables::default(),
        frame: None,
        meta: Meta::default(),
        scans: 0,
        seen_bits: [[0u16; 64]; 4],
    };
    while decoder.segment()? {}
    decoder.finish()
}

/// A big-endian 16-bit number.
fn u16_at(bytes: &[u8], at: usize) -> usize {
    (bytes[at] as usize) << 8 | bytes[at + 1] as usize
}

impl<'a> Decoder<'a> {
    /// The next marker's code. After a scan, bytes before the marker are
    /// passed over, as libjpeg does; elsewhere a marker must come next.
    fn next_marker(&mut self) -> Result<u8, Error> {
        let data = self.data;
        if self.after_scan {
            while self.pos < data.len()
                && !(data[self.pos] == 0xFF && !matches!(data.get(self.pos + 1), Some(0 | 0xFF)))
            {
                self.pos += 1;
            }
            self.after_scan = false;
        }
        match data.get(self.pos) {
            None => return Err(Error::Truncated),
            Some(0xFF) => {}
            Some(_) => return Err(Error::Invalid("expected a marker")),
        }
        // Any number of 0xFF fill bytes may come before the code.
        while data.get(self.pos) == Some(&0xFF) {
            self.pos += 1;
        }
        let code = *data.get(self.pos).ok_or(Error::Truncated)?;
        self.pos += 1;
        Ok(code)
    }

    /// The bytes of the segment at `pos`, after its length.
    fn body(&mut self) -> Result<&'a [u8], Error> {
        let data = self.data;
        if self.pos + 2 > data.len() {
            return Err(Error::Truncated);
        }
        let len = u16_at(data, self.pos);
        if len < 2 {
            return Err(Error::Invalid("segment length under 2"));
        }
        let body = data.get(self.pos + 2..self.pos + len).ok_or(Error::Truncated)?;
        self.pos += len;
        Ok(body)
    }

    /// Reads the next marker and its segment (and scan). Returns false at
    /// the end of the picture (EOI).
    fn segment(&mut self) -> Result<bool, Error> {
        let marker = self.next_marker()?;
        match marker {
            0xD9 => return Ok(false),
            // A stray restart marker or TEM has no segment; libjpeg passes
            // over them.
            0xD0..=0xD7 | 0x01 => return Ok(true),
            0xD8 => return Err(Error::Invalid("second SOI marker")),
            0x00 | 0x02..=0xBF => return Err(Error::Invalid("reserved marker")),
            _ => {}
        }
        let body = self.body()?;
        match marker {
            0xC0 | 0xC1 => self.frame(false, body)?,
            0xC2 => self.frame(true, body)?,
            0xC3 => return Err(Error::Unsupported("lossless JPEG")),
            0xC5..=0xC7 | 0xDE | 0xDF => return Err(Error::Unsupported("hierarchical JPEG")),
            0xC8 => return Err(Error::Unsupported("JPEG extension")),
            0xC9..=0xCF => return Err(Error::Unsupported("arithmetic coding")),
            0xC4 => self.huffman_tables(body)?,
            0xDB => self.quant_tables(body)?,
            0xDD => self.restart_interval(body)?,
            0xDA => self.scan(body)?,
            0xDC => return Err(Error::Unsupported("height given by a DNL marker")),
            0xE0..=0xEF => self.meta.read(marker - 0xE0, body)?,
            // COM and the JPGn extensions: nothing that changes the pixels.
            _ => {}
        }
        Ok(true)
    }

    /// DQT: one or more quantisation tables, 8- or 16-bit, in zigzag order.
    fn quant_tables(&mut self, mut body: &[u8]) -> Result<(), Error> {
        while let Some(&head) = body.first() {
            let (wide, id) = (head >> 4, (head & 15) as usize);
            if wide > 1 || id > 3 {
                return Err(Error::Invalid("bad quantisation table header"));
            }
            let size = if wide == 1 { 128 } else { 64 };
            let values = body.get(1..1 + size).ok_or(Error::Invalid("short DQT segment"))?;
            let mut table = [0u16; 64];
            for (i, &at) in ZIGZAG.iter().enumerate() {
                table[at] = if wide == 1 { u16_at(values, 2 * i) as u16 } else { values[i] as u16 };
            }
            self.tables.quant[id] = Some(table);
            body = &body[1 + size..];
        }
        Ok(())
    }

    /// DHT: one or more Huffman tables.
    fn huffman_tables(&mut self, mut body: &[u8]) -> Result<(), Error> {
        while let Some(&head) = body.first() {
            let (class, id) = (head >> 4, (head & 15) as usize);
            if class > 1 || id > 3 {
                return Err(Error::Invalid("bad Huffman table header"));
            }
            let counts: &[u8; 16] =
                body.get(1..17).and_then(|c| c.try_into().ok()).ok_or(Error::Invalid("short DHT segment"))?;
            let total: usize = counts.iter().map(|&c| c as usize).sum();
            if total > 256 {
                return Err(Error::Invalid("Huffman table has too many codes"));
            }
            let values = body.get(17..17 + total).ok_or(Error::Invalid("short DHT segment"))?;
            let table = Huffman::new(counts, values)?;
            if class == 0 {
                self.tables.dc[id] = Some(table);
            } else {
                self.tables.ac[id] = Some(table);
            }
            body = &body[17 + total..];
        }
        Ok(())
    }

    /// DRI: how many MCUs come between restart markers.
    fn restart_interval(&mut self, body: &[u8]) -> Result<(), Error> {
        if body.len() != 2 {
            return Err(Error::Invalid("DRI segment is not 2 bytes"));
        }
        self.tables.restart_interval = u16_at(body, 0);
        Ok(())
    }

    /// SOF0, SOF1 or SOF2: the picture's size and components. Memory for
    /// the samples is taken only once the size is known to be allowed.
    fn frame(&mut self, progressive: bool, body: &[u8]) -> Result<(), Error> {
        if self.frame.is_some() {
            return Err(Error::Invalid("more than one frame"));
        }
        if body.len() < 6 {
            return Err(Error::Invalid("short SOF segment"));
        }
        if body[0] != 8 {
            return Err(Error::Unsupported("precision other than 8 bits"));
        }
        let (height, width, count) = (u16_at(body, 1), u16_at(body, 3), body[5] as usize);
        if height == 0 {
            return Err(Error::Unsupported("height given by a DNL marker"));
        }
        match count {
            1 | 3 => {}
            0 => return Err(Error::Invalid("frame without components")),
            4 => return Err(Error::Unsupported("CMYK or YCCK")),
            _ => return Err(Error::Unsupported("2 or more than 4 components")),
        }
        if body.len() != 6 + 3 * count {
            return Err(Error::Invalid("SOF length does not match its components"));
        }
        check_size(width as u32, height as u32)?;
        let mut sampling: Vec<(u8, usize, usize, usize)> = Vec::with_capacity(count);
        for spec in body[6..].chunks_exact(3) {
            let (id, h, v, table) = (spec[0], (spec[1] >> 4) as usize, (spec[1] & 15) as usize, spec[2] as usize);
            if !(1..=4).contains(&h) || !(1..=4).contains(&v) || table > 3 {
                return Err(Error::Invalid("bad component in SOF"));
            }
            if sampling.iter().any(|&(other, ..)| other == id) {
                return Err(Error::Invalid("two components with one id"));
            }
            // A picture of one component has blocks one at a time, whatever
            // its sampling factors say.
            sampling.push(if count == 1 { (id, 1, 1, table) } else { (id, h, v, table) });
        }
        let h_max = sampling.iter().map(|s| s.1).max().unwrap_or(1);
        let v_max = sampling.iter().map(|s| s.2).max().unwrap_or(1);
        if sampling.iter().any(|&(_, h, v, _)| h_max % h != 0 || v_max % v != 0) {
            return Err(Error::Unsupported("sampling factors that do not divide the largest"));
        }
        let mcus_across = width.div_ceil(8 * h_max);
        let mcus_down = height.div_ceil(8 * v_max);
        let components = sampling
            .into_iter()
            .map(|(id, h, v, table)| {
                let (blocks_across, blocks_down) = (mcus_across * h, mcus_down * v);
                let blocks = blocks_across * blocks_down;
                Component {
                    id,
                    h,
                    v,
                    table,
                    quant: None,
                    blocks_across,
                    blocks_down,
                    width: (width * h).div_ceil(h_max),
                    height: (height * v).div_ceil(v_max),
                    plane: if progressive { Vec::new() } else { vec![0; blocks * 64] },
                    coefs: if progressive { vec![[0; 64]; blocks] } else { Vec::new() },
                }
            })
            .collect();
        self.frame = Some(Frame { progressive, width, height, mcus_across, mcus_down, components });
        Ok(())
    }

    /// SOS: a scan's header, then its entropy-coded data.
    fn scan(&mut self, body: &[u8]) -> Result<(), Error> {
        let frame = self.frame.as_mut().ok_or(Error::Invalid("scan before the frame"))?;
        self.scans += 1;
        if self.scans > MAX_SCANS {
            return Err(Error::Invalid("too many scans"));
        }
        let scan = parse_scan(frame, &self.tables, body)?;
        if frame.progressive {
            let mask: u16 = match scan.kind {
                Kind::DcFirst | Kind::AcFirst => (!0u16 << scan.shift) & 0x3FFF,
                Kind::DcRefine | Kind::AcRefine => 1u16 << scan.shift,
                Kind::Sequential => 0,
            };
            for &(index, ..) in &scan.components {
                for coef in scan.start..=scan.end {
                    let bits = &mut self.seen_bits[index][coef];
                    if (*bits & mask) != 0 {
                        return Err(Error::Invalid("repeated or overlapping progressive scan"));
                    }
                    *bits |= mask;
                }
            }
        }
        for &(index, ..) in &scan.components {
            let component = &mut frame.components[index];
            if component.quant.is_none() {
                component.quant =
                    Some(self.tables.quant[component.table].ok_or(Error::Invalid("missing quantisation table"))?);
            }
        }
        let mut bits = Bits::new(self.data, self.pos);
        decode_scan(frame, &self.tables, &scan, &mut bits)?;
        self.pos = bits.pos;
        self.after_scan = true;
        Ok(())
    }

    /// The picture, once the EOI marker is reached.
    fn finish(mut self) -> Result<Image, Error> {
        let frame = self.frame.take().ok_or(Error::Invalid("no frame"))?;
        let icc = self.meta.icc()?;
        let rgb = frame.components.len() == 3
            && match (self.meta.jfif, self.meta.adobe_transform) {
                (true, _) => false,
                (false, Some(transform)) => transform == 0,
                (false, None) => frame.components.iter().map(|c| c.id).eq(*b"RGB"),
            };
        let (h_max, v_max) = (
            frame.components.iter().map(|c| c.h).max().unwrap_or(1),
            frame.components.iter().map(|c| c.v).max().unwrap_or(1),
        );
        let mut planes = Vec::with_capacity(frame.components.len());
        for component in frame.components {
            let quant = component.quant.ok_or(Error::Invalid("a component has no scan"))?;
            let stride = component.blocks_across * 8;
            let data = if frame.progressive { samples(&component, &quant) } else { component.plane };
            planes.push(Plane {
                data,
                stride,
                width: component.width,
                height: component.height,
                h_ratio: h_max / component.h,
                v_ratio: v_max / component.v,
            });
        }
        let pixels = color::to_rgba(&planes, frame.width, frame.height, rgb);
        let orientation = self.meta.orientation.unwrap_or(1);
        let (width, height, pixels) = color::orient(pixels, frame.width, frame.height, orientation);
        let image = Image::new(width as u32, height as u32, pixels).ok_or(Error::TooLarge)?;
        Ok(image.with_icc(icc))
    }
}

/// The samples of a progressive component from its coefficients: only the
/// blocks that hold part of the picture.
fn samples(component: &Component, quant: &[u16; 64]) -> Vec<u8> {
    let stride = component.blocks_across * 8;
    let mut plane = vec![0u8; stride * component.blocks_down * 8];
    for by in 0..component.height.div_ceil(8) {
        for bx in 0..component.width.div_ceil(8) {
            let block = &component.coefs[by * component.blocks_across + bx];
            dct::inverse(block, quant, &mut plane[by * 8 * stride + bx * 8..], stride);
        }
    }
    plane
}

/// The header of a scan, checked against the frame and the tables.
fn parse_scan(frame: &Frame, tables: &Tables, body: &[u8]) -> Result<Scan, Error> {
    let count = *body.first().ok_or(Error::Invalid("short SOS segment"))? as usize;
    if !(1..=4).contains(&count) || body.len() != 4 + 2 * count {
        return Err(Error::Invalid("bad SOS segment"));
    }
    let mut components: Vec<(usize, usize, usize)> = Vec::with_capacity(count);
    for spec in body[1..1 + 2 * count].chunks_exact(2) {
        let index = frame.components.iter().position(|c| c.id == spec[0]);
        let index = index.ok_or(Error::Invalid("scan of a component not in the frame"))?;
        let (dc, ac) = ((spec[1] >> 4) as usize, (spec[1] & 15) as usize);
        if dc > 3 || ac > 3 {
            return Err(Error::Invalid("bad Huffman table number"));
        }
        if components.iter().any(|&(other, ..)| other == index) {
            return Err(Error::Invalid("component twice in one scan"));
        }
        components.push((index, dc, ac));
    }
    if count > 1 {
        let blocks: usize = components.iter().map(|&(i, ..)| frame.components[i].h * frame.components[i].v).sum();
        if blocks > MAX_MCU_BLOCKS {
            return Err(Error::Invalid("too many blocks in an MCU"));
        }
    }
    let rest = &body[1 + 2 * count..];
    let (start, end, high, low) = (rest[0] as usize, rest[1] as usize, (rest[2] >> 4) as u32, (rest[2] & 15) as u32);
    let kind = if !frame.progressive {
        // libjpeg reads a sequential scan as a whole one, whatever its band.
        Kind::Sequential
    } else {
        let band_ok = if start == 0 { end == 0 } else { start <= end && end <= 63 && count == 1 };
        if !band_ok || low > 13 || (high != 0 && high != low + 1) {
            return Err(Error::Invalid("bad progressive scan parameters"));
        }
        match (start, high) {
            (0, 0) => Kind::DcFirst,
            (0, _) => Kind::DcRefine,
            (_, 0) => Kind::AcFirst,
            _ => Kind::AcRefine,
        }
    };
    for &(_, dc, ac) in &components {
        let needs_dc = matches!(kind, Kind::Sequential | Kind::DcFirst);
        let needs_ac = matches!(kind, Kind::Sequential | Kind::AcFirst | Kind::AcRefine);
        if (needs_dc && tables.dc[dc].is_none()) || (needs_ac && tables.ac[ac].is_none()) {
            return Err(Error::Invalid("scan uses a Huffman table that is not defined"));
        }
    }
    Ok(Scan { components, kind, start, end, shift: low })
}

/// What a scan carries from block to block: the last DC coefficient of
/// each of its components, and the progressive band with its run of
/// empty blocks.
struct Carry {
    preds: [i32; 4],
    band: Band,
}

/// Reads every MCU of a scan, with its restart markers.
fn decode_scan(frame: &mut Frame, tables: &Tables, scan: &Scan, bits: &mut Bits) -> Result<(), Error> {
    // A scan of one component goes through its blocks one at a time, over
    // just the blocks that hold part of the picture.
    let (across, down) = match scan.components.as_slice() {
        [(index, ..)] => {
            let c = &frame.components[*index];
            (c.width.div_ceil(8), c.height.div_ceil(8))
        }
        _ => (frame.mcus_across, frame.mcus_down),
    };
    let single = scan.components.len() == 1;
    let band = Band { start: scan.start, end: scan.end, shift: scan.shift, eob_run: 0 };
    let mut carry = Carry { preds: [0; 4], band };
    let interval = tables.restart_interval;
    for mcu in 0..across * down {
        if interval > 0 && mcu > 0 && mcu % interval == 0 {
            bits.restart(((mcu / interval - 1) % 8) as u8)?;
            carry.preds = [0; 4];
            carry.band.eob_run = 0;
        }
        let (mx, my) = (mcu % across, mcu / across);
        for (n, &(index, ..)) in scan.components.iter().enumerate() {
            let component = &mut frame.components[index];
            let (h, v) = if single { (1, 1) } else { (component.h, component.v) };
            for y in 0..v {
                for x in 0..h {
                    decode_block(component, tables, scan, (n, mx * h + x, my * v + y), bits, &mut carry)?;
                }
            }
        }
    }
    Ok(())
}

/// Reads one block of `component`, the `n`th of the scan, at block
/// position `bx`, `by`.
fn decode_block(
    component: &mut Component,
    tables: &Tables,
    scan: &Scan,
    (n, bx, by): (usize, usize, usize),
    bits: &mut Bits,
    carry: &mut Carry,
) -> Result<(), Error> {
    let (_, dc, ac) = scan.components[n];
    let dc_table = tables.dc[dc].as_ref();
    let ac_table = tables.ac[ac].as_ref();
    let missing = Error::Invalid("scan uses a Huffman table that is not defined");
    let (pred, band) = (&mut carry.preds[n], &mut carry.band);
    if let Kind::Sequential = scan.kind {
        let mut block = [0i16; 64];
        let (Some(dc_table), Some(ac_table)) = (dc_table, ac_table) else { return Err(missing) };
        entropy::sequential(bits, dc_table, ac_table, pred, &mut block)?;
        let quant = component.quant.as_ref().ok_or(Error::Invalid("missing quantisation table"))?;
        let stride = component.blocks_across * 8;
        dct::inverse(&block, quant, &mut component.plane[by * 8 * stride + bx * 8..], stride);
        return Ok(());
    }
    let block = &mut component.coefs[by * component.blocks_across + bx];
    match scan.kind {
        Kind::DcFirst => entropy::dc_first(bits, dc_table.ok_or(missing)?, pred, band.shift, block),
        Kind::DcRefine => entropy::dc_refine(bits, band.shift, block),
        Kind::AcFirst => entropy::ac_first(bits, ac_table.ok_or(missing)?, band, block),
        _ => entropy::ac_refine(bits, ac_table.ok_or(missing)?, band, block),
    }
}
