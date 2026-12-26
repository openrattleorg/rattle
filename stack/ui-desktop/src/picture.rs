//! The pixels of a page, and the PNG file (RFC 2083) that holds them.
//!
//! Owns `Picture`. Pure: `crate::picture` takes one, and writing the file is the program's. Never absorbs the
//! compression, which is `compress`.

/// What a page looks like.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    /// Four bytes for each pixel (red, green, blue and opacity, in sRGB), from the top left, row by row.
    pub rgba: Vec<u8>,
}

/// Without the pixels, which would fill the screen when a test fails.
impl std::fmt::Debug for Picture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Picture {{ {} by {} }}", self.width, self.height)
    }
}

impl Picture {
    /// The colour at `x` from the left and `y` from the top; none outside the picture.
    pub fn pixel(&self, x: usize, y: usize) -> Option<[u8; 4]> {
        if x >= self.width {
            return None;
        }
        let start = y.checked_mul(self.width)?.checked_add(x)?.checked_mul(4)?;
        self.rgba.get(start..)?.first_chunk().copied()
    }

    /// The picture as a PNG file. The same pixels always give the same bytes.
    pub fn png(&self) -> Vec<u8> {
        const EIGHT_BITS_RGBA: [u8; 5] = [8, 6, 0, 0, 0];
        let row_bytes = self.width.max(1).checked_mul(4).expect("picture width overflows");
        let cap = self.rgba.len().checked_add(self.height).expect("picture size overflows");
        assert!(
            u32::try_from(self.width).is_ok()
                && u32::try_from(self.height).is_ok()
                && self.height.checked_mul(self.width).and_then(|p| p.checked_mul(4)) == Some(self.rgba.len()),
            "picture dimensions do not match rgba buffer"
        );
        let mut rows = Vec::with_capacity(cap);
        for row in self.rgba.chunks(row_bytes) {
            rows.push(0); // no filter
            rows.extend_from_slice(row);
        }
        let side = |length: usize| u32::try_from(length).unwrap_or(u32::MAX).to_be_bytes();
        let mut data = vec![0x78, 0x01]; // a zlib stream (RFC 1950)
        data.extend(compress::deflate(&rows));
        data.extend(adler32(&rows).to_be_bytes());
        let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
        chunk(&mut file, b"IHDR", &[&side(self.width)[..], &side(self.height), &EIGHT_BITS_RGBA].concat());
        chunk(&mut file, b"sRGB", &[0]);
        chunk(&mut file, b"IDAT", &data);
        chunk(&mut file, b"IEND", &[]);
        file
    }
}

/// The length of the data, the kind, the data, and a CRC-32 of the last two.
fn chunk(file: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    let len = u32::try_from(data.len()).expect("PNG chunk exceeds 4 GiB");
    file.extend(len.to_be_bytes());
    let start = file.len();
    file.extend_from_slice(kind);
    file.extend_from_slice(data);
    let check = compress::crc32(&file[start..]);
    file.extend(check.to_be_bytes());
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in bytes {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    b << 16 | a
}
