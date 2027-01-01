//! The entropy-coded data of a scan: the bits between the markers, the
//! Huffman codes they are written in, and the coefficients of one block as
//! each kind of scan sends them (sequential, and the four kinds of
//! progressive scan, Annex G of the standard).

use super::ZIGZAG;
use crate::Error;

/// The largest size category of a DC difference in an 8-bit file.
const MAX_DC_SIZE: u32 = 11;
/// The largest size category of an AC coefficient in an 8-bit file.
const MAX_AC_SIZE: u32 = 10;
/// The largest coefficient a block may hold. No 8-bit picture needs more,
/// so a larger one is damage, and refusing it keeps the sums small.
const MAX_COEF: i32 = 2047;
/// How many bits of a code the quick table looks at.
const QUICK_BITS: u32 = 9;

/// The bits of a scan, read from the top of each byte. A 0xFF byte in the
/// data is followed by a 0x00 that is not data; a 0xFF followed by anything
/// else is a marker, where the bits stop.
pub(super) struct Bits<'a> {
    data: &'a [u8],
    /// The next byte not yet in `buf`.
    pub(super) pos: usize,
    /// The bits not yet used, from the top; below them, zeros.
    buf: u64,
    /// How many bits of `buf` are real.
    count: u32,
}

impl<'a> Bits<'a> {
    /// The bits of `data` from byte `pos` on.
    pub(super) fn new(data: &'a [u8], pos: usize) -> Bits<'a> {
        Bits { data, pos, buf: 0, count: 0 }
    }

    /// Moves bytes into `buf` until it is nearly full or a marker or the end
    /// of the file is reached.
    fn fill(&mut self) {
        while self.count <= 56 {
            let Some(&byte) = self.data.get(self.pos) else { return };
            if byte == 0xFF {
                if self.data.get(self.pos + 1) != Some(&0) {
                    return;
                }
                self.pos += 2;
            } else {
                self.pos += 1;
            }
            self.buf |= (byte as u64) << (56 - self.count);
            self.count += 8;
        }
    }

    /// The next 16 bits without using them; zeros past the end of the data.
    fn peek16(&mut self) -> u32 {
        if self.count < 16 {
            self.fill();
        }
        (self.buf >> 48) as u32
    }

    /// Uses `n` bits. Using bits past the end of the data means the scan
    /// was cut short.
    fn skip(&mut self, n: u32) -> Result<(), Error> {
        if n > self.count {
            return Err(Error::Truncated);
        }
        self.buf <<= n;
        self.count -= n;
        Ok(())
    }

    /// The next `n` bits (at most 16) as a number.
    fn take(&mut self, n: u32) -> Result<u32, Error> {
        if n == 0 {
            return Ok(0);
        }
        let value = self.peek16() >> (16 - n);
        self.skip(n)?;
        Ok(value)
    }

    /// One bit.
    fn bit(&mut self) -> Result<bool, Error> {
        Ok(self.take(1)? == 1)
    }

    /// The next `size` bits as a signed number, the way JPEG writes them:
    /// a leading 0 bit means a negative number (Figure F.12, `EXTEND`).
    fn signed(&mut self, size: u32) -> Result<i32, Error> {
        let value = self.take(size)? as i32;
        if size > 0 && value < 1 << (size - 1) { Ok(value - (1 << size) + 1) } else { Ok(value) }
    }

    /// Drops the bits left before a restart marker, and reads that marker,
    /// which must be `RSTn` with `n` the one expected.
    pub(super) fn restart(&mut self, expected: u8) -> Result<(), Error> {
        self.buf = 0;
        self.count = 0;
        if self.data.get(self.pos) != Some(&0xFF) {
            return Err(if self.pos >= self.data.len() {
                Error::Truncated
            } else {
                Error::Invalid("no restart marker")
            });
        }
        while self.data.get(self.pos) == Some(&0xFF) {
            self.pos += 1;
        }
        match self.data.get(self.pos) {
            None => Err(Error::Truncated),
            Some(&m) if m == 0xD0 + expected => {
                self.pos += 1;
                Ok(())
            }
            Some(_) => Err(Error::Invalid("restart marker out of order")),
        }
    }
}

/// A Huffman table (section C of the standard): a quick table for codes of
/// up to `QUICK_BITS` bits, and the first and last code of each length for
/// the rest.
pub(super) struct Huffman {
    /// For each `QUICK_BITS`-bit prefix: the code's length shifted up by 8
    /// and its symbol, or 0 when the code is longer.
    quick: [u16; 1 << QUICK_BITS],
    /// The largest code of each length, or -1 when there is none.
    max_code: [i32; 17],
    /// For each length, what to add to a code to find its symbol's index.
    offset: [i32; 17],
    values: Vec<u8>,
}

impl Huffman {
    /// The table with `counts[i]` codes of length `i + 1` for the symbols in
    /// `values`, in order. Refuses a table whose codes do not fit their
    /// lengths, or that would use a code of all 1 bits, as libjpeg does.
    pub(super) fn new(counts: &[u8; 16], values: &[u8]) -> Result<Huffman, Error> {
        let mut table =
            Huffman { quick: [0; 1 << QUICK_BITS], max_code: [-1; 17], offset: [0; 17], values: values.to_vec() };
        let mut code: i32 = 0;
        let mut index: i32 = 0;
        for len in 1..=16u32 {
            let count = counts[len as usize - 1] as i32;
            if code + count >= 1 << len {
                return Err(Error::Invalid("Huffman table has too many codes"));
            }
            if count > 0 {
                table.offset[len as usize] = index - code;
                for c in code..code + count {
                    table.add_quick(len, c, values[(index + c - code) as usize]);
                }
                code += count;
                index += count;
                table.max_code[len as usize] = code - 1;
            }
            code <<= 1;
        }
        Ok(table)
    }

    /// Puts code `code` of length `len` in the quick table, if short enough.
    fn add_quick(&mut self, len: u32, code: i32, symbol: u8) {
        if len > QUICK_BITS {
            return;
        }
        let shift = QUICK_BITS - len;
        let first = (code as usize) << shift;
        let entry = (len as u16) << 8 | symbol as u16;
        self.quick[first..first + (1 << shift)].fill(entry);
    }

    /// The next symbol in `bits`.
    fn decode(&self, bits: &mut Bits) -> Result<u8, Error> {
        let peek = bits.peek16();
        let quick = self.quick[(peek >> (16 - QUICK_BITS)) as usize];
        if quick != 0 {
            bits.skip(quick as u32 >> 8)?;
            return Ok(quick as u8);
        }
        for len in QUICK_BITS + 1..=16 {
            let code = (peek >> (16 - len)) as i32;
            if code <= self.max_code[len as usize] {
                bits.skip(len)?;
                let index = (code + self.offset[len as usize]) as usize;
                return self.values.get(index).copied().ok_or(Error::Invalid("bad Huffman code"));
            }
        }
        Err(Error::Invalid("bad Huffman code"))
    }
}

/// `value`, or an error if it is larger than a coefficient may be.
fn in_range(value: i32) -> Result<i16, Error> {
    if value.abs() > MAX_COEF {
        return Err(Error::Invalid("coefficient out of range"));
    }
    Ok(value as i16)
}

/// A DC difference: its size category, then that many bits.
fn dc_difference(bits: &mut Bits, table: &Huffman) -> Result<i32, Error> {
    let size = table.decode(bits)? as u32;
    if size > MAX_DC_SIZE {
        return Err(Error::Invalid("DC difference too large"));
    }
    bits.signed(size)
}

/// The DC coefficient from the difference to `pred`, the last one of the
/// same component, which it becomes.
fn dc(bits: &mut Bits, table: &Huffman, pred: &mut i32) -> Result<i32, Error> {
    let value = *pred + dc_difference(bits, table)?;
    in_range(value)?;
    *pred = value;
    Ok(value)
}

/// A whole block of a sequential scan (section F.2.2).
pub(super) fn sequential(
    bits: &mut Bits,
    dc_table: &Huffman,
    ac_table: &Huffman,
    pred: &mut i32,
    block: &mut [i16; 64],
) -> Result<(), Error> {
    block[0] = dc(bits, dc_table, pred)? as i16;
    let mut k = 1;
    while k < 64 {
        let rs = ac_table.decode(bits)?;
        let (run, size) = ((rs >> 4) as usize, (rs & 15) as u32);
        if size == 0 {
            if run != 15 {
                break;
            }
            k += 16;
            continue;
        }
        k += run;
        if k > 63 || size > MAX_AC_SIZE {
            return Err(Error::Invalid("AC coefficient out of range"));
        }
        block[ZIGZAG[k]] = bits.signed(size)? as i16;
        k += 1;
    }
    Ok(())
}

/// The first bits of a block's DC coefficient, in a progressive scan.
pub(super) fn dc_first(
    bits: &mut Bits,
    table: &Huffman,
    pred: &mut i32,
    shift: u32,
    block: &mut [i16; 64],
) -> Result<(), Error> {
    let value = dc(bits, table, pred)?;
    block[0] = in_range(value << shift)?;
    Ok(())
}

/// One more bit of a block's DC coefficient.
pub(super) fn dc_refine(bits: &mut Bits, shift: u32, block: &mut [i16; 64]) -> Result<(), Error> {
    if bits.bit()? {
        block[0] |= 1 << shift;
    }
    Ok(())
}

/// The spectral band and bit position of a progressive AC scan, and the
/// count of blocks still to skip at the end of a band (`EOBRUN`).
pub(super) struct Band {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) shift: u32,
    pub(super) eob_run: u32,
}

impl Band {
    /// Reads the length of a run of empty bands: `2^run` plus `run` bits.
    fn read_eob_run(&mut self, bits: &mut Bits, run: u32) -> Result<(), Error> {
        self.eob_run = (1 << run) + bits.take(run)?;
        Ok(())
    }
}

/// The first bits of a block's AC coefficients in `band` (section G.1.2.2).
pub(super) fn ac_first(bits: &mut Bits, table: &Huffman, band: &mut Band, block: &mut [i16; 64]) -> Result<(), Error> {
    if band.eob_run > 0 {
        band.eob_run -= 1;
        return Ok(());
    }
    let mut k = band.start;
    while k <= band.end {
        let rs = table.decode(bits)?;
        let (run, size) = ((rs >> 4) as u32, (rs & 15) as u32);
        if size == 0 {
            if run < 15 {
                band.read_eob_run(bits, run)?;
                band.eob_run -= 1;
                break;
            }
            k += 16;
            continue;
        }
        k += run as usize;
        if k > band.end || size > MAX_AC_SIZE {
            return Err(Error::Invalid("AC coefficient out of range"));
        }
        block[ZIGZAG[k]] = in_range(bits.signed(size)? << band.shift)?;
        k += 1;
    }
    Ok(())
}

/// One more bit of each coefficient already known in the band, from `k`
/// on, and `zeros` zero coefficients passed over before stopping (all of
/// them when `zeros` is `None`). Returns where it stopped.
fn refine_known(
    bits: &mut Bits,
    band: &Band,
    mut k: usize,
    mut zeros: Option<u32>,
    block: &mut [i16; 64],
) -> Result<usize, Error> {
    let bit = 1i16 << band.shift;
    while k <= band.end {
        let coef = &mut block[ZIGZAG[k]];
        if *coef != 0 {
            if bits.bit()? && *coef & bit == 0 {
                let more = if *coef >= 0 { bit } else { -bit };
                // Only bits sent in an order that no writer uses add up to more than an i16.
                *coef = coef.checked_add(more).ok_or(Error::Invalid("coefficient out of range"))?;
            }
        } else if let Some(left) = zeros.as_mut() {
            if *left == 0 {
                break;
            }
            *left -= 1;
        }
        k += 1;
    }
    Ok(k)
}

/// One more bit of a block's AC coefficients in `band`, and the
/// coefficients that become non-zero at this bit (section G.1.2.3).
pub(super) fn ac_refine(bits: &mut Bits, table: &Huffman, band: &mut Band, block: &mut [i16; 64]) -> Result<(), Error> {
    let mut k = band.start;
    if band.eob_run == 0 {
        while k <= band.end {
            let rs = table.decode(bits)?;
            let (run, size) = ((rs >> 4) as u32, (rs & 15) as u32);
            let mut value = 0;
            if size == 0 {
                if run < 15 {
                    band.read_eob_run(bits, run)?;
                    break;
                }
            } else if size == 1 {
                value = if bits.bit()? { 1i16 << band.shift } else { -1i16 << band.shift };
            } else {
                return Err(Error::Invalid("refinement coefficient larger than one bit"));
            }
            k = refine_known(bits, band, k, Some(run), block)?;
            if value != 0 {
                if k > band.end {
                    return Err(Error::Invalid("AC coefficient out of range"));
                }
                block[ZIGZAG[k]] = value;
            }
            k += 1;
        }
    }
    if band.eob_run > 0 {
        refine_known(bits, band, k, None, block)?;
        band.eob_run -= 1;
    }
    Ok(())
}
