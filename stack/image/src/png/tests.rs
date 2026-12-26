use super::{SIGNATURE, chunk, decode, encode};
use crate::{Error, Image};

/// A file and the pixels it holds, as 8-bit RGBA.
struct Fixture {
    width: u32,
    height: u32,
    file: &'static str,
    rgba: &'static str,
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn every_colour_type_depth_and_interlacing_reads_as_other_decoders_read_it() {
    for (name, f) in ALL {
        let image = decode(&hex(f.file)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!((image.width(), image.height()), (f.width, f.height), "{name}");
        assert_eq!(image.pixels(), &hex(f.rgba)[..], "{name}");
    }
}

/// A file of `chunks` after the signature, each with its CRC-32.
fn file(chunks: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = SIGNATURE.to_vec();
    for (kind, data) in chunks {
        chunk(&mut out, kind, data);
    }
    out
}

fn ihdr(width: u32, height: u32, depth: u8, colour: u8) -> Vec<u8> {
    let mut data = width.to_be_bytes().to_vec();
    data.extend_from_slice(&height.to_be_bytes());
    data.extend_from_slice(&[depth, colour, 0, 0, 0]);
    data
}

/// A 2 × 2 RGB picture, filter type 0, with `extra` chunks before IDAT.
fn small(extra: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut chunks = vec![(b"IHDR", ihdr(2, 2, 8, 2))];
    chunks.extend(extra.iter().cloned());
    chunks.push((b"IDAT", compress::zlib(&[0, 1, 2, 3, 4, 5, 6, 0, 7, 8, 9, 10, 11, 12])));
    chunks.push((b"IEND", Vec::new()));
    file(&chunks)
}

/// Bytes that look like nothing: a linear congruential generator.
fn noise(len: usize, seed: u32) -> Vec<u8> {
    let mut x = seed;
    (0..len)
        .map(|_| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (x >> 16) as u8
        })
        .collect()
}

fn picture(width: u32, height: u32, pixels: impl Fn(u32, u32) -> [u8; 4]) -> Image {
    let bytes = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| pixels(x, y)).collect();
    Image::new(width, height, bytes).unwrap()
}

/// The colour type and bit depth a file was written with.
fn layout(file: &[u8]) -> (u8, u8) {
    (file[25], file[24])
}

#[test]
fn what_is_written_reads_back_as_the_same_pixels() {
    let random = noise(37 * 23 * 4, 1);
    let pictures = [
        picture(37, 23, |x, y| [(x * 7) as u8, (y * 11) as u8, (x * y) as u8, 255]),
        picture(37, 23, |x, y| [(x * 7) as u8, (y * 11) as u8, (x * y) as u8, (x + y * 9) as u8]),
        picture(37, 23, |x, y| {
            let i = ((y * 37 + x) * 4) as usize;
            [random[i], random[i + 1], random[i + 2], random[i + 3]]
        }),
        picture(37, 23, |x, y| {
            let g = (x * 5 + y) as u8;
            [g, g, g, 255]
        }),
        picture(37, 23, |x, _| {
            let g = (x * 5) as u8;
            [g, g, g, (x * 3) as u8]
        }),
        picture(1, 1, |_, _| [9, 8, 7, 6]),
        picture(300, 1, |x, _| [(x % 3) as u8 * 100, 0, 0, 255]),
        picture(1, 300, |_, y| [0, (y % 17) as u8, 0, if y % 5 == 0 { 0 } else { 255 }]),
    ];
    for (i, image) in pictures.iter().enumerate() {
        let written = encode(image);
        assert_eq!(decode(&written).as_ref(), Ok(image), "picture {i}");
        assert_eq!(encode(image), written, "picture {i} gives other bytes the second time");
    }
}

#[test]
fn the_smallest_layout_that_keeps_every_pixel_is_written() {
    // Opaque colour with more than 256 colours: RGB, no alpha.
    let colour = picture(40, 40, |x, y| [(x * 6) as u8, (y * 6) as u8, 100, 255]);
    assert_eq!(layout(&encode(&colour)), (2, 8));
    // With alpha: RGBA.
    let alpha = picture(40, 40, |x, y| [(x * 6) as u8, (y * 6) as u8, 100, (x + y) as u8]);
    assert_eq!(layout(&encode(&alpha)), (6, 8));
    // Grey with many levels: grey, no palette.
    let grey = picture(256, 4, |x, y| {
        let g = x as u8 ^ (y as u8 * 77);
        [g, g, g, 255]
    });
    assert_eq!(layout(&encode(&grey)), (0, 8));
    // Two colours, scattered: a palette of 1 bit; four: 2 bits; sixteen: 4
    // bits; 200: 8 bits. (Smooth runs of many colours can come out smaller
    // filtered as RGB, and are written so.)
    let scatter = noise(64 * 64, 2);
    for (count, depth) in [(2, 1), (4, 2), (16, 4), (200, 8)] {
        let few = picture(64, 64, |x, y| {
            let i = (scatter[(y * 64 + x) as usize] as u32 * 7 % count) as u8;
            [i, 255 - i, i / 2, 255]
        });
        let written = encode(&few);
        assert_eq!(layout(&written), (3, depth), "{count} colours");
        assert_eq!(decode(&written).as_ref(), Ok(&few));
    }
    // A palette with some alpha keeps tRNS to the last entry that has it.
    let icons = picture(64, 64, |x, y| match scatter[(y * 64 + x) as usize] % 3 {
        0 => [0, 0, 0, 0],
        1 => [255, 0, 0, 128],
        _ => [0, 0, 255, 255],
    });
    let written = encode(&icons);
    assert_eq!(layout(&written), (3, 2));
    let trns = written.windows(4).position(|w| w == b"tRNS").unwrap();
    assert_eq!(&written[trns - 4..trns + 6], &[0, 0, 0, 2, b't', b'R', b'N', b'S', 0, 128]);
}

#[test]
fn an_icc_profile_is_carried_from_the_file_read_to_the_file_written() {
    let profile = noise(3_000, 4);
    let image = picture(5, 5, |x, y| [x as u8 * 50, y as u8 * 50, 0, 255]).with_icc(Some(profile.clone()));
    let written = encode(&image);
    let read = decode(&written).unwrap();
    assert_eq!(read.icc(), Some(&profile[..]));
    assert_eq!(read, image);
    // A profile in a file from elsewhere: the name, method 0, then zlib.
    let mut iccp = b"sRGB IEC61966-2.1\0\0".to_vec();
    iccp.extend_from_slice(&compress::zlib(b"not really a profile"));
    assert_eq!(decode(&small(&[(b"iCCP", iccp)])).unwrap().icc(), Some(&b"not really a profile"[..]));
}

#[test]
fn a_colour_space_that_is_not_srgb_is_unsupported_unless_srgb_or_iccp_comes_first() {
    let gamma = |g: u32| (b"gAMA", g.to_be_bytes().to_vec());
    assert!(decode(&small(&[gamma(45_455)])).is_ok());
    assert!(decode(&small(&[gamma(45_000)])).is_ok());
    assert!(matches!(decode(&small(&[gamma(100_000)])), Err(Error::Unsupported(_))));
    assert!(decode(&small(&[(b"sRGB", vec![0]), gamma(100_000)])).is_ok());
    let srgb = [31_270u32, 32_900, 64_000, 33_000, 30_000, 60_000, 15_000, 6_000];
    let chrm = |c: [u32; 8]| (b"cHRM", c.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<_>>());
    assert!(decode(&small(&[chrm(srgb)])).is_ok());
    // Display P3's red.
    let mut p3 = srgb;
    p3[2..4].copy_from_slice(&[68_000, 32_000]);
    assert!(matches!(decode(&small(&[chrm(p3)])), Err(Error::Unsupported(_))));
    assert!(decode(&small(&[(b"cICP", vec![1, 13, 0, 1])])).is_ok());
    // BT.2100 PQ.
    assert!(matches!(decode(&small(&[(b"cICP", vec![9, 16, 0, 1])])), Err(Error::Unsupported(_))));
    // Duplicate or late colour chunks, and a second sRGB/iCCP chunk, are ignored (first wins).
    let mut iccp1 = b"p1\0\0".to_vec();
    iccp1.extend_from_slice(&compress::zlib(b"first"));
    let mut iccp2 = b"p2\0\0".to_vec();
    iccp2.extend_from_slice(&compress::zlib(b"second"));
    assert_eq!(decode(&small(&[(b"iCCP", iccp1.clone()), (b"iCCP", iccp2.clone())])).unwrap().icc(), Some(&b"first"[..]));
    assert!(decode(&small(&[(b"sRGB", vec![0]), (b"sRGB", vec![1]), gamma(100_000)])).is_ok());
    assert!(decode(&small(&[gamma(45_455), gamma(100_000)])).is_ok());
    assert!(decode(&small(&[chrm(srgb), chrm(p3)])).is_ok());
    assert_eq!(decode(&small(&[(b"sRGB", vec![0]), (b"iCCP", iccp1.clone())])).unwrap().icc(), None);
    assert_eq!(decode(&small(&[(b"iCCP", iccp1.clone()), (b"sRGB", vec![0])])).unwrap().icc(), Some(&b"first"[..]));
    let idat = (b"IDAT", compress::zlib(&[0, 1, 2, 3, 4]));
    let trailing_srgb = file(&[(b"IHDR", ihdr(1, 1, 8, 6)), gamma(100_000), idat.clone(), (b"sRGB", vec![0]), (b"IEND", Vec::new())]);
    assert!(matches!(decode(&trailing_srgb), Err(Error::Unsupported(_))));
    let trailing_ok = file(&[
        (b"IHDR", ihdr(1, 1, 8, 6)),
        idat,
        (b"iCCP", iccp1),
        (b"sRGB", vec![0]),
        (b"gAMA", 100_000u32.to_be_bytes().to_vec()),
        (b"cHRM", p3.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<_>>()),
        (b"cICP", vec![9, 16, 0, 1]),
        (b"IEND", Vec::new()),
    ]);
    assert_eq!(decode(&trailing_ok).unwrap().icc(), None);
}

#[test]
fn an_animated_png_and_an_unknown_critical_chunk_are_unsupported_and_an_unknown_ancillary_one_is_skipped() {
    let actl = (b"acTL", vec![0, 0, 0, 2, 0, 0, 0, 0]);
    assert_eq!(decode(&small(&[actl])), Err(Error::Unsupported("an animated PNG")));
    assert!(matches!(decode(&small(&[(b"ABCD", vec![1])])), Err(Error::Unsupported(_))));
    assert!(decode(&small(&[(b"abCD", vec![1, 2, 3]), (b"tEXt", b"Comment\0hello".to_vec())])).is_ok());
}

#[test]
fn a_damaged_file_is_an_error_and_never_a_panic() {
    let good = encode(&picture(13, 9, |x, y| [(x * 19) as u8, (y * 29) as u8, (x ^ y) as u8, (x * y) as u8]));
    for cut in 0..good.len() {
        assert_eq!(
            decode(&good[..cut]).err().map(|e| matches!(e, Error::Truncated | Error::Invalid(_))),
            Some(true),
            "cut at {cut}"
        );
    }
    // Every byte of a chunk's type, data or CRC is covered by the CRC.
    for at in 12..good.len() {
        let mut bad = good.clone();
        bad[at] ^= 0x10;
        assert!(decode(&bad).is_err(), "byte {at}");
    }
    let mut x = 7u32;
    for _ in 0..3_000 {
        x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let mut bad = good.clone();
        let at = (x >> 8) as usize % bad.len();
        bad[at] = (x >> 24) as u8;
        let _ = decode(&bad);
    }
    // With the CRCs made right again, the decoder itself has to refuse.
    let fixed = |chunks: &[(&[u8; 4], Vec<u8>)]| decode(&file(chunks));
    let idat = |raw: &[u8]| (b"IDAT", compress::zlib(raw));
    let end = (b"IEND", Vec::new());
    assert_eq!(
        fixed(&[(b"IHDR", ihdr(1, 1, 8, 2)), idat(&[5, 1, 2, 3]), end.clone()]),
        Err(Error::Invalid("a filter type that is not 0 to 4"))
    );
    assert_eq!(
        fixed(&[(b"IHDR", ihdr(1, 1, 8, 2)), idat(&[0, 1, 2]), end.clone()]),
        Err(Error::Invalid("less pixel data than the picture holds"))
    );
    assert!(matches!(
        fixed(&[(b"IHDR", ihdr(1, 1, 8, 2)), idat(&[0, 1, 2, 3, 4]), end.clone()]),
        Err(Error::Invalid(_))
    ));
    assert_eq!(
        fixed(&[(b"IHDR", ihdr(1, 1, 3, 2)), idat(&[0, 1]), end.clone()]),
        Err(Error::Invalid("a bit depth its colour type does not allow"))
    );
    let palette = (b"PLTE", vec![1, 2, 3, 4, 5, 6]);
    assert_eq!(
        fixed(&[(b"IHDR", ihdr(1, 1, 8, 3)), palette.clone(), idat(&[0, 2]), end.clone()]),
        Err(Error::Invalid("a palette index past the end of the palette"))
    );
    assert_eq!(
        fixed(&[(b"IHDR", ihdr(1, 1, 8, 3)), palette.clone(), idat(&[0, 1]), end.clone()]).unwrap().pixels(),
        &[4, 5, 6, 255]
    );
    assert_eq!(
        fixed(&[(b"IHDR", ihdr(1, 1, 8, 3)), idat(&[0, 0]), end.clone()]),
        Err(Error::Invalid("a palette picture with no PLTE chunk"))
    );
    let raw = compress::zlib(&[0, 1, 2, 3]);
    let (a, b) = raw.split_at(4);
    let split = [
        (b"IHDR", ihdr(1, 1, 8, 2)),
        (b"IDAT", a.to_vec()),
        (b"tEXt", b"a\0b".to_vec()),
        (b"IDAT", b.to_vec()),
        end.clone(),
    ];
    assert_eq!(fixed(&split), Err(Error::Invalid("IDAT chunks that are not consecutive")));
    assert_eq!(fixed(&[(b"IHDR", ihdr(1, 1, 8, 2)), end.clone()]), Err(Error::Invalid("no IDAT chunk")));
    assert_eq!(
        fixed(&[(b"tEXt", b"a\0b".to_vec()), end.clone()]),
        Err(Error::Invalid("a first chunk that is not IHDR"))
    );
}

#[test]
fn a_file_too_large_is_refused_before_its_pixels_are_kept() {
    let end = (b"IEND", Vec::new());
    let idat = (b"IDAT", compress::zlib(&[0]));
    assert_eq!(
        decode(&file(&[(b"IHDR", ihdr(65_535, 65_535, 8, 6)), idat.clone(), end.clone()])),
        Err(Error::TooLarge)
    );
    assert_eq!(decode(&file(&[(b"IHDR", ihdr(0, 5, 8, 6)), idat, end])), Err(Error::TooLarge));
    // A small stream that inflates to far more than the picture holds stops
    // at the picture's size.
    let bomb = compress::zlib(&vec![0u8; 10_000_000]);
    let chunks = [(b"IHDR", ihdr(10, 10, 8, 0)), (b"IDAT", bomb), (b"IEND", Vec::new())];
    assert!(matches!(decode(&file(&chunks)), Err(Error::Invalid(_))));
}

// BEGIN GENERATED FIXTURES
// Written by png_fixtures.py, checked against Pillow 13.0.0 and ImageMagick;
// run it again rather than editing these by hand.

/// Grey, 1 bits.
const GREY_1: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070100000000f6158af00000000a4944415478da6358b58031f435\
          535bc065550000000a49444154680233c33196d06f0ca1c36b8db60000000a494441540e8cabbe01004da407918d1e405100\
          00000049454e44ae426082",
    rgba: "ffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffff\
          ffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff\
          000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff0000\
          00ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ff\
          ffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffff\
          ffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff000000ffffffffff\
          000000ffffffffff",
};

/// Grey, 2 bits.
const GREY_2: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070200000000b1b5f0200000000c4944415478da63d8b87103e331\
          867f4ccc0bb4300000000c49444154a1a121ccf19a5a2cae0cff19e5ccf5900000000d494441548e1d3bc228cdf017009421\
          0a3e6fc94c290000000049454e44ae426082",
    rgba: "aaaaaaffffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffff000000ffffffffff0000\
          00ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ff000000ff555555ffaaaaaaff\
          ffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaff555555ffaaaaaaffffffffff000000ff5555\
          55ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffff\
          000000ff555555ffaaaaaaffffffffff000000ffffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaa\
          aaffffffffff000000ff555555ff000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffff000000ff\
          555555ffaaaaaaff",
};

/// Grey, 4 bits.
const GREY_4: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b0000000704000000003ef50580000000134944415478da63f07cdcab7e30\
          8171deac59ab66cd6272930bce9700000013494441540d0d750d0d603e5ec05051f083253474d6fbd0ab72a59e0000001449\
          444154d90c976ac436447d605407aa5835110000a7156e4e7786210000000049454e44ae426082",
    rgba: "444444ff999999ffeeeeeeff333333ff888888ffddddddff222222ff777777ffccccccff111111ff666666ff999999ffeeee\
          eeff333333ff888888ffddddddff222222ff777777ffccccccff111111ff666666ffbbbbbbffeeeeeeff333333ff888888ff\
          ddddddff222222ff777777ffccccccff111111ff666666ffbbbbbbff000000ff333333ff888888ffddddddff222222ff7777\
          77ffccccccff111111ff666666ffbbbbbbff000000ff555555ff888888ffddddddff222222ff777777ffccccccff111111ff\
          666666ffbbbbbbff000000ff555555ffaaaaaaffddddddff222222ff777777ffccccccff111111ff666666ffbbbbbbff0000\
          00ff555555ffaaaaaaffffffffff222222ff777777ffccccccff111111ff666666ffbbbbbbff000000ff555555ffaaaaaaff\
          ffffffff444444ff",
};

/// Grey, 8 bits.
const GREY_8: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070800000000fb05e881000000144944415478da63e890dde47ea7\
          906db6c1d128c6d8a970c0c79ebb70000000144944415474150198df996e35dd0a044082e5ea54882090629fda19c8000000\
          1549444154d8e876bb807596fe91c877cd8c6d08bd00a0672f5a167de0350000000049454e44ae426082",
    rgba: "888888ff1d1d1dffb2b2b2ff474747ffdcdcdcff717171ff060606ff9b9b9bff303030ffc5c5c5ff5a5a5aff5d5d5dfff2f2\
          f2ff878787ff1c1c1cffb1b1b1ff464646ffdbdbdbff707070ff050505ff9a9a9aff2f2f2fff323232ffc7c7c7ff5c5c5cff\
          f1f1f1ff868686ff1b1b1bffb0b0b0ff454545ffdadadaff6f6f6fff040404ff070707ff9c9c9cff313131ffc6c6c6ff5b5b\
          5bfff0f0f0ff858585ff1a1a1affafafafff444444ffd9d9d9ffdcdcdcff717171ff060606ff9b9b9bff303030ffc5c5c5ff\
          5a5a5affefefefff848484ff191919ffaeaeaeffb1b1b1ff464646ffdbdbdbff707070ff050505ff9a9a9aff2f2f2fffc4c4\
          c4ff595959ffeeeeeeff838383ff868686ff1b1b1bffb0b0b0ff454545ffdadadaff6f6f6fff040404ff999999ff2e2e2eff\
          c3c3c3ff585858ff",
};

/// Grey, 16 bits.
const GREY_16: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000071000000000ab9534c2000000264944415478da63982d60b8f484\
          55dcf9af29dd3f95fa762afbef78e65bf38871eed3e953a74f9d868441c232bcab00000026494441542413f355e6ab4c5799\
          912098176c7476abafe9d9ad3e5bcf6e85b04098052c3b15a46a3a9cc5e7acb00c00000026494441547c9561a5a5fdb96bc9\
          393f987b6729196c3fee13fbf04b593737e31a3e74eb401800ff464f28ec00c7680000000049454e44ae426082",
    rgba: "9a9a9aff313131ffc7c7c7ff5e5e5efff4f4f4ff8b8b8bff222222ffb8b8b8ff4f4f4fffe5e5e5ff7c7c7cff9d9d9dff3434\
          34ffcacacaff616161fff7f7f7ff8e8e8eff252525ffbbbbbbff525252ffe8e8e8ff7f7f7fffa0a0a0ff373737ffcdcdcdff\
          646464fffafafaff919191ff282828ffbebebeff555555ffebebebff828282ffa3a3a3ff3a3a3affd0d0d0ff676767fffdfd\
          fdff949494ff2b2b2bffc1c1c1ff585858ffeeeeeeff858585ffa6a6a6ff3d3d3dffd3d3d3ff6a6a6aff010101ff979797ff\
          2e2e2effc4c4c4ff5b5b5bfff1f1f1ff888888ffa9a9a9ff404040ffd6d6d6ff6d6d6dff040404ff9a9a9aff313131ffc7c7\
          c7ff5e5e5efff4f4f4ff8b8b8bffabababff424242ffd8d8d8ff6f6f6fff060606ff9c9c9cff333333ffc9c9c9ff606060ff\
          f6f6f6ff8d8d8dff",
};

/// Colour type 2, 8 bits.
const RGB_8: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070802000000510c200a000000294944415478da6348d2fdf1fd50\
          6f4fb892e29beddb1a7dbcc51e3e585d56eac0cd7575c1fc2c5393ffa718cd99e904c7980000002949444154ce4ec50b98ae\
          1202ccb71dd5b68280a929843485f0b6c20559604aa74e85d248245890a13b4c51e1f5c9ea26630000002949444154b6ad0d\
          de5ea20feeaf2a2db1e7e2bc327f5ea689f1bf932726c7c56a7c664cd0fe86dfa50014ff8e56619371530000000049454e44\
          ae426082",
    rgba: "622df8fff7c28dff8c5722ff21ecb7ffb6814cff4b16e1ffe0ab76ff75400bff0ad5a0ff9f6a35ff34ffcaff3702cdffcc97\
          62ff612cf7fff6c18cff8b5621ff20ebb6ffb5804bff4a15e0ffdfaa75ff743f0aff09d49fff0cd7a2ffa16c37ff3601ccff\
          cb9661ff602bf6fff5c08bff8a5520ff1feab5ffb47f4aff4914dfffdea974ffe1ac77ff76410cff0bd6a1ffa06b36ff3500\
          cbffca9560ff5f2af5fff4bf8aff89541fff1ee9b4ffb37e49ffb6814cff4b16e1ffe0ab76ff75400bff0ad5a0ff9f6a35ff\
          34ffcaffc9945fff5e29f4fff3be89ff88531eff8b5621ff20ebb6ffb5804bff4a15e0ffdfaa75ff743f0aff09d49fff9e69\
          34ff33fec9ffc8935eff5d28f3ff602bf6fff5c08bff8a5520ff1feab5ffb47f4aff4914dfffdea974ff733e09ff08d39eff\
          9d6833ff32fdc8ff",
};

/// Colour type 2, 16 bits.
const RGB_16: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000071002000000019cfc49000000524944415478da63f89cf45f97eb\
          47e7f7a98716f62af4e8845b286d573cf4e6dc76df6d918da93e4fbc3f88fd7e58f5a06df5a432c15259074dee155c9bafee\
          5f6037df2b2bccf4aac983ff6f4e317e336762e23d3b6ddf4fe7e70000005249444154eab4a9d3c170da54041b938f4d9689\
          f92ad355661c90094d8e09bb6cfd6d56476eb5b35b7d81f0ecd6335bcf9afa9a42d867216c53306bab0f580ea20e55250b86\
          a9538110d9cea9e86c74950c8cddbc61920b5c3f6600000052494441548a331416bf5ebf4d6fab55839bf751af8ba2771e44\
          df4f5f555cfaa9e49f3d175727e7942b0be6cbcfd3ce3437d9667cf0dfd9933e272226a7c43d8e7daff1eb33234b8280b6f4\
          3752831039f0017096e7b7874e86800000000049454e44ae426082",
    rgba: "f2fe0bff8995a1ff202c38ffb6c2ceff4d5965ffe3effbff7a8692ff111d29ffa7b3bfff3e4a56ffd4e0ecfff5020eff8c98\
          a4ff232f3bffb9c5d1ff505c68ffe6f2feff7d8995ff14202cffaab6c2ff414d59ffd7e3effff80511ff8f9ba7ff26323eff\
          bcc8d4ff535f6bffe9f502ff808c98ff17232fffadb9c5ff44505cffdae6f2fffb0813ff929ea9ff293540ffbfcbd6ff5662\
          6dffecf804ff838f9aff1a2631ffb0bcc7ff47535effdde9f4fffe0a16ff95a0acff2c3743ffc2cdd9ff596470ffeffa07ff\
          86919dff1d2834ffb3becaff4a5561ffe0ebf7ff020d19ff98a3afff2f3a46ffc5d0dcff5c6773fff2fd0aff8994a0ff1f2b\
          37ffb5c1cdff4c5864ffe2eefaff04101cff9aa6b2ff313d49ffc7d3dfff5e6a76fff4010dff8b97a3ff222e3affb8c4d0ff\
          4f5b67ffe5f1fdff",
};

/// Colour type 4, 8 bits.
const GREY_ALPHA_8: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b00000007080400000074677fd60000001f4944415478da6338d21fa9f26e\
          67b39fc4e3b5154ebcd717e598339e9996c83833652ac172cf280000001f4944415416c074152b60e6f9b4d574ebd6ada660\
          622b8c60014a4dbd0a23e00c86b73bf4fd574a00000020494441549a7cc51fad2977e4b9b630db8ce1f4d404adaffbbb180f\
          f562b31200d7235fd24c4ba3740000000049454e44ae426082",
    rgba: "c4c4c48f59595924eeeeeeb98383834e181818e3adadad784242420dd7d7d7a26c6c6c37010101cc96969661999999642e2e\
          2ef9c3c3c38e58585823edededb88282824d171717e2acacac774141410cd6d6d6a16b6b6b366e6e6e39030303ce98989863\
          2d2d2df8c2c2c28d57575722ecececb78181814c161616e1ababab764040400b4343430ed8d8d8a36d6d6d38020202cd9797\
          97622c2c2cf7c1c1c18c56565621ebebebb68080804b151515e0181818e3adadad784242420dd7d7d7a26c6c6c37010101cc\
          969696612b2b2bf6c0c0c08b55555520eaeaeab5edededb88282824d171717e2acacac774141410cd6d6d6a16b6b6b360000\
          00cb959595602a2a2af5bfbfbf8ac2c2c28d57575722ecececb78181814c161616e1ababab764040400bd5d5d5a06a6a6a35\
          ffffffca9494945f",
};

/// Colour type 4, 16 bits.
const GREY_ALPHA_16: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b00000007100400000024f7a3950000003b4944415478da637876e4537f6d\
          64a78af03bf99dab9ab7f9394af83cbebef671459e53152fcb758145b373969b1b31da9e3931ed4a22e3cb995f53a64f9d06\
          dfe647790000003c4944415484d3c1101f8b89f92a3264c2cb62aee4a9ff7466eb59d3b35bcf6ef5ddea6b0a62f96ef5818a\
          9c05b27ca1723e5b59a03aa7c2cd988a61135c8ee1cbc76af07d0000003c494441545b861ddd4dd37d95c4751fed5873a4dc\
          df319ae7e9b58f0b6bb23bcc8419e44eaf9cba35c141cbfbebb5fd8fba18bf1f62ee25e431180d0085519dde57ec9f210000\
          000049454e44ae426082",
    rgba: "e6e6e6f27d7d7d8914141420aaaaaab64141414dd7d7d7e36e6e6e7a050505119b9b9ba73232323ec8c8c8d4e9e9e9f48080\
          808b17171722adadadb84444444fdadadae57171717c080808139e9e9ea935353540cbcbcbd6ecececf78383838e19191925\
          afafafbb46464652dcdcdce87373737f0a0a0a16a0a0a0ac37373743cdcdcdd9eeeeeefa858585911c1c1c28b2b2b2be4949\
          4955dfdfdfeb767676820d0d0d19a3a3a3af3a3a3a46d0d0d0dcf1f1f1fd888888941f1f1f2bb5b5b5c14c4c4c58e2e2e2ee\
          797979851010101ca6a6a6b23d3d3d49d3d3d3dff4f4f4018b8b8b972222222eb8b8b8c44f4f4f5be5e5e5f17c7c7c881313\
          131fa9a9a9b54040404cd6d6d6e2f7f7f7048e8e8e9a25252531bbbbbbc75252525ee8e8e8f47f7f7f8b16161621acacacb7\
          4343434ed9d9d9e4",
};

/// Colour type 6, 8 bits.
const RGBA_8: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070806000000de6eb75d000000334944415478da6350fbb8a77d77\
          5ba04c80f4b38d4f3754bb55b90adce6bfb5b46049be15ab25cbf959e766a6e827ebfd3cf2e3705f24e31fa5c42f00000033\
          49444154ef631363a6120998ae9200986d9539de6ddd6a0a045b41c0742b844666c2192c504d5381100dc085e00c067fa9a7\
          1b9eacaf72537cafe10000003349444154ad74e1bfc5777349fee23c4b160be67333cfce48d64bd2fd71f8fba1de889e70a5\
          b78a6fb63731aabcdfd54aac07018b30bfd26577d95b0000000049454e44ae426082",
    rgba: "26f1bc87bb86511c501be6b1e5b07b467a4510db0fdaa570a46f3a053904cf9ace99642f632ef9c4f8c38e59fbc6915c905b\
          26f125f0bb86ba85501b4f1ae5b0e4af7a4579440fda0ed9a46fa36e39043803ce99cd98632ed09b66316530fbc6fac5905b\
          8f5a25f024efba85b9844f1a4e19e4afe3ae794478430ed90dd8a36ea26d3803a5703b063a05d09bcf9a6530642ffac5f9c4\
          8f5a8e5924ef23eeb984b8834e194d18e3aee2ad784377420dd87a4510db0fdaa570a46f3a053904cf9ace99642f632ef9c4\
          f8c38e598d5823ee22edb883b7824d184c17e2ad4f1ae5b0e4af7a4579440fda0ed9a46fa36e39043803ce99cd98632e622d\
          f8c3f7c28d588c5722ed21ecb78224efba85b9844f1a4e19e4afe3ae794478430ed90dd8a36ea26d38033702cd98cc97622d\
          612cf7c2f6c18c57",
};

/// Colour type 6, 16 bits.
const RGBA_16: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b0000000710060000008efe6b1e000000654944415478da63b8a5f6f4e3c7\
          3d7fdb0b76d7b475044e91610f1096967ba6b571eed3951bb6561f7433a97270f51108bf7d9affdaad474bdf15242ec9cdaf\
          b46a65fd61c9c2c27f5e7a56dfb9593397a56cd2574d36d4b3f9e97164f78fe3872ff7dd8f64bcf3fbc5288a167300000065\
          49444154b12f131962a64f05c169603c0dca82c16950882c42481d13f355046482627c2244ab2bb6ad54aee7607d77762b10\
          9afa9a9e054120db17087db6fa9a9ed98ae08344ce6e8588f8824571ab6341b3712a14638598aab0eb038930bcf0ff22f5ff\
          29f786ba273db20e8500000066494441545deba7552d7215ad5474d1e5b7b8b5866ffbcdc34bcee73b2df6cb8bb24c63b969\
          f194f9c3b93f33f3cf56cf684f9eacc79624a42bfb43f3f09cef2b0e6de93d1061dc631feead14f6f694e2d5370fb7bf6d62\
          7cadf2ed3dd32ebe564a230b9d0f00e35e3b2804bc4f7b0000000049454e44ae426082",
    rgba: "d9e5f1fd707c889407131f2b9da9b5c134404c58cad6e2ee616d7985f704101b8e9aa6b125313d48bbc7d3dedce8f400737f\
          8b960a16222da0acb8c337434f5acdd9e5f064707c87fa07131e919da9b42834404bbecad6e1dfebf60376828d990d192430\
          a3afbac63a46515dd0dce7f367737e8afd0a152194a0abb72b37424ec1cdd8e4e2eef9067985909c101b2733a6b1bdc93d48\
          5460d3deeaf66a75818d010c182497a2aeba2e394551c4cfdbe7e5f0fc097c87939f131e2a36a9b4c0cc404b5763d6e1edf9\
          6d788490040f1b279aa5b1bd313c4854c7d2deeae7f3ff0c7e8a96a215212d39abb7c3cf424e5a66d8e4f0fc6f7b87930612\
          1e2a9ca8b4c0333f4b57c9d5e1edeaf6030e818d99a41824303baebac6d145515d68dbe7f3fe727e8a950915212c9fabb7c2\
          36424e59ccd8e4ef",
};

/// A palette of 2 colours, 1 bits, the first half with alpha.
const PALETTE_1: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070103000000e4a0251e00000006504c544500070d499ed4f41aba\
          140000000174524e530040e6d8660000000a4944415478da6358b58031f435535bc065550000000a49444154680233c33196\
          d06f0ca1c36b8db60000000a494441540e8cabbe01004da407918d1e40510000000049454e44ae426082",
    rgba: "499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499e\
          d4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff\
          00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff0007\
          0d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00\
          499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499e\
          d4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff00070d00499ed4ff\
          00070d00499ed4ff",
};

/// A palette of 4 colours, 2 bits, the first half with alpha.
const PALETTE_2: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070203000000a3005fce0000000c504c544500070d499ed492359b\
          dbcc62e89a39900000000274524e5300614c269cf60000000c4944415478da633876ec08a334c35fa6b1ee4f750000000c49\
          444154c0c010e66a65251651867f0cc24f64970000000c49444154d2d2128c390c0c007d2206f7f3cd76270000000049454e\
          44ae426082",
    rgba: "dbcc62ff00070d00499ed46192359bffdbcc62ff00070d00499ed46192359bffdbcc62ff00070d00499ed46100070d00499e\
          d46192359bffdbcc62ff00070d00499ed46192359bffdbcc62ff00070d00499ed46192359bff499ed46192359bffdbcc62ff\
          00070d00499ed46192359bffdbcc62ff00070d00499ed46192359bffdbcc62ff92359bffdbcc62ff00070d00499ed4619235\
          9bffdbcc62ff00070d00499ed46192359bffdbcc62ff00070d00dbcc62ff00070d00499ed46192359bffdbcc62ff00070d00\
          499ed46192359bffdbcc62ff00070d00499ed46100070d00499ed46192359bffdbcc62ff00070d00499ed46192359bffdbcc\
          62ff00070d00499ed46192359bff499ed46192359bffdbcc62ff00070d00499ed46192359bffdbcc62ff00070d00499ed461\
          92359bffdbcc62ff",
};

/// A palette of 16 colours, 4 bits, the first half with alpha.
const PALETTE_4: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b0000000704030000002c40aa6e00000030504c544500070d499ed492359b\
          dbcc622463296dfaf0b691b7ff287e48bf4591560cdaedd323849a6c1b61b5b228fe49ef47e0b6f7abcdef0000000874524e\
          530061c22384e546a763e41274000000134944415478da63b0b85423b62180b177d6ac55b36633b9b31395a6000000134944\
          41548686ba860630ef2b60a8682864090d9df5def553796064000000144944415421c3c16cd6f59e0f18c5802a564d0200e0\
          1e144aa8ea65780000000049454e44ae426082",
    rgba: "dbcc622348bf45ffb5b228ff92359bc2ff287ea76c1b61ff499ed461b691b74623849aff00070d006dfaf0e548bf45ffb5b2\
          28ff92359bc2ff287ea76c1b61ff499ed461b691b74623849aff00070d006dfaf0e5daedd3ffb5b228ff92359bc2ff287ea7\
          6c1b61ff499ed461b691b74623849aff00070d006dfaf0e5daedd3ff47e0b6ff92359bc2ff287ea76c1b61ff499ed461b691\
          b74623849aff00070d006dfaf0e5daedd3ff47e0b6ff24632984ff287ea76c1b61ff499ed461b691b74623849aff00070d00\
          6dfaf0e5daedd3ff47e0b6ff2463298491560cff6c1b61ff499ed461b691b74623849aff00070d006dfaf0e5daedd3ff47e0\
          b6ff2463298491560cfffe49efff499ed461b691b74623849aff00070d006dfaf0e5daedd3ff47e0b6ff2463298491560cff\
          fe49efffdbcc6223",
};

/// A palette of 256 colours, 8 bits, the first half with alpha.
const PALETTE_8: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070803000000e9b0476f00000300504c544500070d499ed492359b\
          dbcc622463296dfaf0b691b7ff287e48bf4591560cdaedd323849a6c1b61b5b228fe49ef47e0b690777dd90e4422a50b6b3c\
          d2b4d399fd6a604601278f98eed82fb521c67c6a5d43b3f40afc8bd14522988eb95fd7502620e7ed697eb4b2157bfbac4244\
          43098ddad0d671971f085e689f25b136ecfacdb343647a8cfb41d592081e29cf67c096b0575df9ee244285eb8b1cb2d4b379\
          1d4a4066e107af78cef80f9541a65c8a3d23d3d4ea1c6bb1650278ae993ff7300640c7cd895e94d2f55b1b8c226423e9adba\
          b0f651773fe83e887f05d116cc1aad9363445aacdb21f572e83e09af87a076d0373d19ce046265cbabfc92f493593d2a2086\
          c1e7cf58ae18ef7561863caa1d03f3b4ca3c4b9185e258ce791f1710e660a7ada93e74f2d53b3b6c028403c9cd9a90163157\
          5fc81ea85fe5f1f6ac3a8d7383243accbb011552c85ee98fa78056f0171d39aee48245abcbdc721473395d0a00a6a1c7ef38\
          8e38cf5581661ccafde31394aa5c2b71a5c238ee59ff37f0c680878dc91e5412b51b5b4ce2a4e3a9ed7a703611377fa8fec8\
          3fc511d68c5a6d53a3041aec9be13532a87ec96fc7603610f7fd598ec4a2258bebbc523453197deae0c681a70f186e58af35\
          a146fceaddc333748a7c0b51c5a2180e39df57d0a6a0676de9fe343295fb7b2cc2c4c3890d5a5056f1179f88dee81fa531b6\
          6c7a4d33c3e4fa0c7bc15512889ea94fe7401630d7dd796ea4c2056b0b9c325433f99dcac0e661872ff84e788f15c126dc0a\
          bda353546a9ceb31e582f82e19bf77b086c0474d09de145275db9b0ca2e4a3692d3a3076d1f7bf68be08ff8551964c9a2d13\
          e3c4da2c5ba175f268be892f0720f650b7bd994e84e2e54b2b7c127413d9bdaaa00641674fd82e986ff5e106bc2a9d837334\
          4abccb110562d84ef99f979066e0272d29bef47255bbbbec820483494d1a1096b1d7df489e28df6571762cba0df303a4ba4c\
          3b8195d248de690f2700d670979db92e6402c52b4b5cf294f3b9dd8a802621476fb80eb84fd501e69c4a7d6393142adcabf1\
          2542b86ed97fb77046c23902ba0000008074524e530061c22384e546a70869ca2b8ced4eaf1071d23394f556b71879da3b9c\
          fd5ebf2081e243a40566c72889ea4bac0d6ecf3091f253b41576d73899fa5bbc1d7edf40a10263c42586e748a90a6bcc2d8e\
          ef50b11273d43596f758b91a7bdc3d9eff60c12283e445a60768c92a8bec4dae0f70d13293f455b61778d93a9bfc5dbe1f8d\
          7e7988000000154944415478da63105e617b29fdcf44b5dd014f195f4c8503a6465657de0000001549444154ab08c06cb2d5\
          742b10980221cbd5ab5341622082c17c64f4a40000001549444154e662daef09aabbfc9f54f2310a22f40200ee272fa8d8d6\
          a4ce0000000049454e44ae426082",
    rgba: "6b3cd233e81fa5ff6502781de2e54bff5fc81e07dcabf1ff598ec4ffd671976653546affd0373d504d1a10ff28df65ffa5c2\
          385d22a50bd29f88deff1c6bb1bc994e84ff163157a693142aff10f7fdff8ddad0050abda3ffe582f8ff6265cb12df489eff\
          5c2b71fcd90e447156f117ffd3d4ea5b50b7bdffcd9a90454a7d63ffc76036ffa2258bff1f085ec79ceb31ff19ce04b196b1\
          d7ff1394aa9b90777d100d5a50ff8a3d23fa0720f6ff8403c9e45fc81e07dcabf1ff598ec4ffd671976653546affd0373d50\
          4d1a10ffcafde33a47e0b6afc4c389ff41a65c991c6bb1bc994e84ff163157a693142aff10f7fdff8ddad0050abda3ff87a0\
          76ef048349ff81661cd9fe49ef4ed90e447156f117ffd3d4ea5b50b7bdffcd9a90454a7d63ffc76036ff444309a4c126dcff\
          3e09af8ebbec82ff",
};

/// RGB, 8 bits, whose tRNS makes one colour transparent.
const RGB_KEY: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070802000000510c200a0000000674524e53000c00d700a21b480b\
          e1000000294944415478da63b064397f6e664ab2decf1f87fb7a239495deeed8dee4eb23fee8e19af232471eee6b0b19f96e\
          8a42407300000029494441542e998a17305d250498dd7584b60281e9563030358590102e986481aa9c0aa5a6a27041802149\
          f7c7f7362069720000002a4944415443bd3de14a8a6fb66f6bf4f1167bf8607559a90337d7d505f3b34c4dfe9f6234673a8b\
          dfa5005f938f110841c0810000000049454e44ae426082",
    rgba: "3904cfffce9964ff632ef9fff8c38eff8d5823ff22edb8ffb7824dff4c17e2ffe1ac77ff76410cff0bd6a1ff0ed9a4ffa36e\
          39ff3803ceffcd9863ff622df8fff7c28dff8c5722ff21ecb7ffb6814cff4b16e1ffe0ab76ffe3ae79ff78430eff0dd8a3ff\
          a26d38ff3702cdffcc9762ff612cf7fff6c18cff8b5621ff20ebb6ffb5804bffb8834eff4d18e3ffe2ad78ff77420dff0cd7\
          a200a16c37ff3601ccffcb9661ff602bf6fff5c08bff8a5520ff8d5823ff22edb8ffb7824dff4c17e2ffe1ac77ff76410cff\
          0bd6a1ffa06b36ff3500cbffca9560ff5f2af5ff622df8fff7c28dff8c5722ff21ecb7ffb6814cff4b16e1ffe0ab76ff7540\
          0bff0ad5a0ff9f6a35ff34ffcaff3702cdffcc9762ff612cf7fff6c18cff8b5621ff20ebb6ffb5804bff4a15e0ffdfaa75ff\
          743f0aff09d49fff",
};

/// Grey, 16 bits, whose tRNS makes one value transparent.
const GREY_16_KEY: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000071000000000ab9534c20000000274524e53934923ffedd5000000\
          264944415478da634828fdced53b5fc564d7c9c0b8e79feb3a4465576f7272674cf69a36753a104e43c2d37f9a76a4000000\
          2649444154a732315f0541a6abcc4810c8337deabbf5ecd6b3a6be5bcf6c85b1ce9ab28064a75d659e0a571f9ce7d8000000\
          2749444154076631e4cd63359e7dc228f6c4a7f8f66f323d1b95dd76de0e28602c2c46b70e4402001a894db83131ff9f0000\
          000049454e44ae426082",
    rgba: "606060fff6f6f6ff8d8d8dff242424ffbababaff515151ffe7e7e7ff7e7e7eff151515ffabababff424242ff636363fff9f9\
          f9ff909090ff272727ffbdbdbdff545454ffeaeaeaff818181ff181818ffaeaeaeff454545ff666666fffcfcfcff93939300\
          2a2a2affc0c0c0ff575757ffedededff848484ff1b1b1bffb1b1b1ff484848ff696969ffffffffff969696ff2d2d2dffc3c3\
          c3ff5a5a5afff0f0f0ff878787ff1d1d1dffb3b3b3ff4a4a4aff6b6b6bff020202ff989898ff2f2f2fffc5c5c5ff5c5c5cff\
          f2f2f2ff898989ff202020ffb6b6b6ff4d4d4dff6e6e6eff050505ff9b9b9bff323232ffc8c8c8ff5f5f5ffff5f5f5ff8c8c\
          8cff232323ffb9b9b9ff505050ff717171ff080808ff9e9e9eff353535ffcbcbcbff626262fff8f8f8ff8f8f8fff262626ff\
          bcbcbcff535353ff",
};

/// Colour type 6, 8 bits, interlaced.
const ADAM7_RGBA_8: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070806000001a96987cb000000394944415478da63989d66f8c799\
          efe612c6f7bb5a0398400488373d49f707f3d109d16adbe734a5271e5b339125040930b80adc5e966fc57a61668afeaff357\
          ee5d0000003949444154c37d912a6f7734fb893f5a5bc10812d0c202980c7e1f9b18a5fa61778bbfd4d375952efc3716e759\
          321fd2e0fd9c95f5ead52b1091052158568995f1c80000003a4944415481004cdf2a08c1a0f7f3487f84f2bb9d4dbe128fd7\
          943bf15e5b9863ce5860cd76712a91806915098079bb2cd38b05d8810210a23001e5079e4d5f0f76f10000000049454e44ae\
          426082",
    rgba: "9b6631fc30fbc691c5905b265a25f0bbefba8550844f1ae519e4af7aae79440f430ed9a4d8a36e396d3803ce703b06d105d0\
          9b669a6530fb2ffac590c48f5a255924efbaeeb9844f834e19e418e3ae79ad78430e420dd8a34510dba6daa5703b6f3a05d0\
          04cf9a6599642ffa2ef9c48fc38e59245823eeb9edb8834e824d18e317e2ad781ae5b07baf7a4510440fdaa5d9a46f3a6e39\
          04cf03ce996498632ef92df8c38ec28d58235722edb8ecb7824defba8550844f1ae519e4af7aae79440f430ed9a4d8a36e39\
          6d3803ce02cd986397622df82cf7c28dc18c5722c48f5a255924efbaeeb9844f834e19e418e3ae79ad78430e420dd8a3d7a2\
          6d386c3702cd01cc976296612cf799642ffa2ef9c48fc38e59245823eeb9edb8834e824d18e317e2ad78ac77420d410cd7a2\
          d6a16c376b3601cc",
};

/// Colour type 0, 2 bits, interlaced.
const ADAM7_GREY_2: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000070200000001c6b2c0b6000000104944415478da63f8c07880e90f\
          73080b03437901a3111f88000000104944415463f94f262506e6721b9659f7183a1a18cf65cf3c0000001149444154a519fe\
          324d9b3683f9f0d6cd00fe120dceff4a70020000000049454e44ae426082",
    rgba: "ffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ff000000ff5555\
          55ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaff555555ffaaaaaaffffffffff\
          000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffffaaaaaaffffffffff000000ff555555ffaaaa\
          aaffffffffff000000ff555555ffaaaaaaffffffffff000000ffffffffff000000ff555555ffaaaaaaffffffffff000000ff\
          555555ffaaaaaaffffffffff000000ff555555ff000000ff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaffffff\
          ffff000000ff555555ffaaaaaaff555555ffaaaaaaffffffffff000000ff555555ffaaaaaaffffffffff000000ff555555ff\
          aaaaaaffffffffff",
};

/// Colour type 2, 16 bits, interlaced.
const ADAM7_RGB_16: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b000000071002000001769bccdf000000694944415478da63b09aed961664\
          f8def9371fdb4dc629ef17ec5ad3cae4fa3e70576ceb02e7357cdb6ffe9ace9624a4cb9c7eb478427d74fff629736635ed4e\
          3c74ecc41a169e106e30e40981b1181c5c7d04c26fe7e6575ab5b2ce9ab92c6593fef1c397fbee477e79cbb083a71d824e35\
          000000694944415459495cf791e55a46ef99e129c9faba5a08a88741335d34b8f3fbc5b17f515caaa21fb45bccfd9da522d6\
          a55416b8b4de98b8786e1e73dea1128d2a5ea9ac9959b35e49bd92cc92cc927a25052181340bdb2a10645dc5a6c5a6c5aac5\
          0686301eeb2a86477a6f7ffe3c6ab902de0000006949444154c21f21adacf6cea6c9c3374422734d6979a3d3b46b8b16aecb\
          61b42df0b40e659b3e751a184e074364363a0f539609643908b2ad823905c1863a0d458e1583c7acbe5d57d698c97f81ff02\
          bf05e780f03c1482f87e503e5c5601c486c803651540fcf30b00fd2fc761a66680030000000049454e44ae426082",
    rgba: "3a4652ffd0dce8ff67737ffffd0a16ff94a0acff2b3743ffc1cdd9ff586470ffeefa07ff85919dff1c2834ff3d4955ffd3df\
          ebff6a7682ff010d19ff97a3afff2e3a46ffc4d0dcff5b6773fff1fd0aff8894a0ff1f2b37ff404c58ffd6e2eeff6d7985ff\
          04101bff9aa6b1ff313d48ffc7d3deff5e6a75fff4010cff8b97a2ff222e39ff434f5affd9e5f0ff707c87ff07131eff9da9\
          b4ff34404bffcad6e1ff616d78fff7040fff8e9aa5ff25313cff46515dffdce7f3ff737e8aff0a1521ffa0abb7ff37424eff\
          cdd8e4ff646f7bfffa0612ff919ca8ff28333fff485460ffdeeaf6ff75818dff0c1824ffa2aebaff394551ffcfdbe7ff6672\
          7efffc0915ff939fabff2a3642ff4b5763ffe1edf9ff788490ff0f1b27ffa5b1bdff3c4854ffd2deeaff697581ff000c18ff\
          96a2aeff2d3945ff",
};

/// Colour type 3, 4 bits, interlaced.
const ADAM7_PALETTE_4: Fixture = Fixture {
    width: 11,
    height: 7,
    file: "89504e470d0a1a0a0000000d494844520000000b0000000704030000015b479af800000030504c54450000001f43713e86e2\
          5dc9537c0cc49b4f35ba92a6d9d517f81888175bf9369e6a55e1db74244c9367bdb2aa2ed1ed9f89f56c2b00000015494441\
          5478da63d8ccf881e9730173e41216170786f8c9d719eb388050000000164944415427bbb83071f93530cfcfcf6159756f01\
          c30b9d0446d6ac081723000000164944415455b366ad9acc0422672d60fe0424672d00007be418602221b7dc000000004945\
          4e44ae426082",
    rgba: "55e1dbff000000ff9b4f35ff369e6affd1ed9fff7c0cc4ff175bf9ffb2aa2eff5dc953fff81888ff9367bdff000000ff9b4f\
          35ff369e6affd1ed9fff7c0cc4ff175bf9ffb2aa2eff5dc953fff81888ff9367bdff3e86e2ff9b4f35ff369e6affd1ed9fff\
          7c0cc4ff175bf9ffb2aa2eff5dc953fff81888ff9367bdff3e86e2ffd9d517ff369e6affd1ed9fff7c0cc4ff175bf9ffb2aa\
          2eff5dc953fff81888ff9367bdff3e86e2ffd9d517ff74244cffd1ed9fff7c0cc4ff175bf9ffb2aa2eff5dc953fff81888ff\
          9367bdff3e86e2ffd9d517ff74244cff1f4371ff7c0cc4ff175bf9ffb2aa2eff5dc953fff81888ff9367bdff3e86e2ffd9d5\
          17ff74244cff1f4371ffba92a6ff175bf9ffb2aa2eff5dc953fff81888ff9367bdff3e86e2ffd9d517ff74244cff1f4371ff\
          ba92a6ff55e1dbff",
};

/// RGBA, 8 bits, interlaced, 3 × 2: four of the seven passes are empty.
const ADAM7_TINY: Fixture = Fixture {
    width: 3,
    height: 2,
    file: "89504e470d0a1a0a0000000d4948445200000003000000020806000001ea73568c000000254944415478da63f0117fb496b1\
          cc91e73ad3c335e54ecc8a6fb6372de3fe78edc3b5dd0b01a4d80db99c1c41470000000049454e44ae426082",
    rgba: "4c17e2ade1ac774276410cd721ecb782b6814c174b16e1ac",
};

const ALL: &[(&str, Fixture)] = &[
    ("GREY_1", GREY_1),
    ("GREY_2", GREY_2),
    ("GREY_4", GREY_4),
    ("GREY_8", GREY_8),
    ("GREY_16", GREY_16),
    ("RGB_8", RGB_8),
    ("RGB_16", RGB_16),
    ("GREY_ALPHA_8", GREY_ALPHA_8),
    ("GREY_ALPHA_16", GREY_ALPHA_16),
    ("RGBA_8", RGBA_8),
    ("RGBA_16", RGBA_16),
    ("PALETTE_1", PALETTE_1),
    ("PALETTE_2", PALETTE_2),
    ("PALETTE_4", PALETTE_4),
    ("PALETTE_8", PALETTE_8),
    ("RGB_KEY", RGB_KEY),
    ("GREY_16_KEY", GREY_16_KEY),
    ("ADAM7_RGBA_8", ADAM7_RGBA_8),
    ("ADAM7_GREY_2", ADAM7_GREY_2),
    ("ADAM7_RGB_16", ADAM7_RGB_16),
    ("ADAM7_PALETTE_4", ADAM7_PALETTE_4),
    ("ADAM7_TINY", ADAM7_TINY),
];
// END GENERATED FIXTURES
