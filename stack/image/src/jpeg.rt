//! JPEG: reading baseline, extended sequential and progressive files with
//! Huffman coding, and writing baseline ones.
//!
//! Reading matches libjpeg-turbo, which Pillow and most browsers use, with
//! its default settings: the same integer inverse DCT ("islow"), the same
//! "fancy" (triangle) upsampling of chroma at half width or height, and the
//! same fixed-point YCbCr to RGB. A file of one component is grey; one of
//! three is YCbCr, or RGB when an Adobe APP14 segment says its transform is
//! 0 or (with neither JFIF nor Adobe segments) its component ids are 'R',
//! 'G' and 'B'. The ICC profile is kept, and the picture is turned upright
//! as its EXIF orientation says, as a browser shows it.
//!
//! Not read, and `Unsupported`: arithmetic coding, lossless and
//! hierarchical files, precision other than 8 bits, CMYK and YCCK (four
//! components), and a height given later by a DNL marker. A progressive
//! file whose scans leave coefficients unsent is read with those as zero,
//! where libjpeg would smooth the blocks.
//!
//! A damaged file is an error, never a panic: a file cut short (scan data
//! that ends early, or no EOI) is `Truncated`, unlike libjpeg, which fills
//! the rest with grey; a code not in its table, a missing table or a
//! coefficient out of range is `Invalid`.
//!
//! Writing is baseline JFIF with 4:2:0 chroma (one component for grey
//! pictures), libjpeg's quality scaling of the tables of Annex K, and
//! Huffman tables made for each picture. It follows libjpeg step by step
//! (colour conversion, downsampling, edge padding, forward DCT, rounding,
//! table building), so a colour picture comes out byte for byte as Pillow
//! writes it with `optimize=True, subsampling=2`.

mod color;
mod dct;
mod decode;
mod encode;
mod entropy;
mod meta;

use crate::{Error, Image};

/// Where each coefficient of a block, in the zigzag order that a file
/// sends them in, sits in the block read row by row (Figure A.6).
const ZIGZAG: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34, 27, 20, 13, 6, 7, 14, 21,
    28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44, 51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54,
    47, 55, 62, 63,
];

/// The picture in `bytes`, a JPEG file, as 8-bit RGBA with alpha 255,
/// upright, with its ICC profile if it has one.
pub fn decode(bytes: &[u8]) -> Result<Image, Error> {
    decode::decode(bytes)
}

/// The bytes of a baseline JPEG file of `image` at `quality`, 1 (smallest)
/// to 100 (best); values outside are taken as the nearest. Quality picks
/// the quantisation tables as libjpeg does: the tables of Annex K.1 scaled
/// by `5000 / quality` percent below 50 and by `200 - 2 × quality` percent
/// from 50 up, each entry rounded and kept within 1 to 255.
///
/// Alpha is ignored, as JPEG has none: callers should encode opaque
/// pictures. The same picture always gives the same bytes. `None` for what
/// JPEG cannot hold: a picture wider or taller than 65535 pixels, or an ICC
/// profile over 255 segments (about 16 MB).
pub fn encode(image: &Image, quality: u8) -> Option<Vec<u8>> {
    encode::encode(image, quality)
}

#[cfg(test)]
mod tests;
