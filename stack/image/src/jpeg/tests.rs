use super::{decode, encode};
use crate::{Error, Image};

/// A file written by another encoder, and the pixels Pillow reads from it.
struct Fixture {
    width: u32,
    height: u32,
    /// The file, in hex.
    file: &'static str,
    /// Pillow's pixels, RGB, upright, in hex.
    rgb: &'static str,
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// Numbers that look like nothing: a linear congruential generator.
fn noise(seed: u32) -> impl FnMut() -> u32 {
    let mut x = seed;
    move || {
        x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        x >> 16
    }
}

/// The red, green and blue of each pixel, checking that alpha is 255.
fn rgb(image: &Image) -> Vec<u8> {
    assert!(image.is_opaque());
    image.pixels().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

/// Reads a fixture and checks it against Pillow's pixels, exactly. The
/// standard would let a decoder round the inverse DCT and the colour
/// conversion otherwise, but this one does libjpeg-turbo's integer
/// arithmetic step by step, so any difference is a mistake: a tolerance
/// would hide the rounding ones.
fn reads_as_pillow(fixture: &Fixture) -> Image {
    let image = decode(&hex(fixture.file)).unwrap();
    assert_eq!((image.width(), image.height()), (fixture.width, fixture.height));
    let (got, want) = (rgb(&image), hex(fixture.rgb));
    let differ = got.iter().zip(&want).filter(|(a, b)| a != b).count();
    assert_eq!(differ, 0, "{differ} channels differ from Pillow's");
    image
}

/// Where the segment with `marker` starts (at its 0xFF), going from
/// segment to segment from the start of the file.
fn find(file: &[u8], marker: u8) -> usize {
    let mut at = 2;
    while file[at + 1] != marker {
        at += 2 + ((file[at + 2] as usize) << 8 | file[at + 3] as usize);
    }
    at
}

/// `file` with an APPn segment holding `body` put right after SOI.
fn with_segment(file: &[u8], n: u8, body: &[u8]) -> Vec<u8> {
    let len = body.len() + 2;
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE0 + n, (len >> 8) as u8, len as u8];
    out.extend_from_slice(body);
    out.extend_from_slice(&file[2..]);
    out
}

/// An EXIF APP1 body whose first directory holds only the orientation.
fn exif(orientation: u16, big_endian: bool) -> Vec<u8> {
    let u16b = |v: u16| if big_endian { v.to_be_bytes() } else { v.to_le_bytes() };
    let u32b = |v: u32| if big_endian { v.to_be_bytes() } else { v.to_le_bytes() };
    let mut out = b"Exif\0\0".to_vec();
    out.extend_from_slice(if big_endian { b"MM\0*" } else { b"II*\0" });
    out.extend_from_slice(&u32b(8));
    out.extend_from_slice(&u16b(1));
    for part in [&u16b(0x0112)[..], &u16b(3), &u32b(1), &u16b(orientation), &[0, 0], &u32b(0)] {
        out.extend_from_slice(part);
    }
    out
}

/// An APP2 body holding piece `seq` of `count` of an ICC profile.
fn icc_piece(seq: u8, count: u8, bytes: &[u8]) -> Vec<u8> {
    [&b"ICC_PROFILE\0"[..], &[seq, count], bytes].concat()
}

#[test]
fn a_grey_file_reads_as_pillow_reads_it() {
    reads_as_pillow(&GREY);
}

#[test]
fn a_file_with_full_size_chroma_reads_as_pillow_reads_it() {
    reads_as_pillow(&YCC_444);
}

#[test]
fn a_file_with_chroma_at_half_width_reads_as_pillow_reads_it() {
    reads_as_pillow(&YCC_422);
}

#[test]
fn a_file_with_chroma_at_half_size_and_a_size_that_is_not_whole_mcus_reads_as_pillow_reads_it() {
    // 17 × 11 is neither whole 16 × 16 MCUs nor whole blocks.
    reads_as_pillow(&YCC_420);
}

#[test]
fn a_progressive_file_reads_as_pillow_reads_it() {
    reads_as_pillow(&PROGRESSIVE);
}

#[test]
fn a_file_with_restart_markers_reads_as_pillow_reads_it() {
    let file = hex(RESTARTS.file);
    assert!(file.windows(2).any(|w| w == [0xFF, 0xD4]), "the fixture has five restart markers");
    reads_as_pillow(&RESTARTS);
}

#[test]
fn an_adobe_file_with_transform_0_reads_as_rgb() {
    let file = hex(ADOBE_RGB.file);
    let app14 = find(&file, 0xEE);
    assert_eq!(file[app14 + 15], 0, "the fixture says its transform is 0");
    reads_as_pillow(&ADOBE_RGB);
}

#[test]
fn files_with_luma_at_four_times_the_width_or_twice_the_height_of_chroma_read_as_pillow_reads_them() {
    reads_as_pillow(&YCC_411);
    reads_as_pillow(&YCC_440);
}

#[test]
fn the_icc_profile_is_kept() {
    let image = reads_as_pillow(&WITH_ICC);
    let want: Vec<u8> = (0..=199).chain(0..=199).collect();
    assert_eq!(image.icc(), Some(&want[..]));
    assert_eq!(decode(&hex(YCC_420.file)).unwrap().icc(), None);
}

#[test]
fn icc_profile_pieces_are_joined_in_the_order_of_their_numbers() {
    let file = hex(YCC_420.file);
    let file = with_segment(&file, 2, &icc_piece(2, 2, b"world"));
    let file = with_segment(&file, 2, &icc_piece(1, 2, b"hello "));
    assert_eq!(decode(&file).unwrap().icc(), Some(&b"hello world"[..]));
    // The order in the file does not matter, only the numbers.
    let file = hex(YCC_420.file);
    let file = with_segment(&file, 2, &icc_piece(1, 2, b"hello "));
    let file = with_segment(&file, 2, &icc_piece(2, 2, b"world"));
    assert_eq!(decode(&file).unwrap().icc(), Some(&b"hello world"[..]));
}

#[test]
fn icc_profile_pieces_that_do_not_add_up_are_invalid() {
    let file = hex(YCC_420.file);
    let cases: [&[(u8, u8)]; 5] = [&[(1, 2)], &[(1, 2), (1, 2)], &[(1, 2), (2, 3)], &[(0, 1)], &[(1, 1), (2, 1)]];
    for pieces in cases {
        let mut damaged = file.clone();
        for &(seq, count) in pieces {
            damaged = with_segment(&damaged, 2, &icc_piece(seq, count, b"x"));
        }
        assert!(matches!(decode(&damaged), Err(Error::Invalid(_))), "{pieces:?}");
    }
}

#[test]
fn an_exif_orientation_of_6_turns_the_picture_upright() {
    let image = reads_as_pillow(&ROTATED);
    assert_eq!((image.width(), image.height()), (11, 17));
}

#[test]
fn every_exif_orientation_shows_as_pillow_shows_it_in_either_byte_order() {
    let base = hex(SMALL);
    for (orientation, &(width, height, want)) in (1..=8).zip(&SMALL_ORIENTED) {
        for big_endian in [false, true] {
            let image = decode(&with_segment(&base, 1, &exif(orientation, big_endian))).unwrap();
            assert_eq!((image.width(), image.height()), (width, height), "orientation {orientation}");
            assert_eq!(rgb(&image), hex(want), "orientation {orientation}");
        }
    }
    // A value that means nothing leaves the picture as it is.
    let image = decode(&with_segment(&base, 1, &exif(9, true))).unwrap();
    assert_eq!(rgb(&image), hex(SMALL_ORIENTED[0].2));
}

/// A picture that changes slowly: what JPEG keeps best.
fn gradient(width: u32, height: u32) -> Image {
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            pixels.extend_from_slice(&[(x * 4) as u8, (y * 5) as u8, ((x + y) * 2) as u8, 255]);
        }
    }
    Image::new(width, height, pixels).unwrap()
}

#[test]
fn a_smooth_picture_comes_back_close_after_encoding_at_quality_90() {
    // Not exact: JPEG drops detail and halves the chroma. On a smooth
    // gradient that costs little: under 2 on average, under 16 anywhere.
    let image = gradient(61, 45);
    let back = decode(&encode(&image, 90).unwrap()).unwrap();
    assert_eq!((back.width(), back.height()), (61, 45));
    let diffs: Vec<u32> = image.pixels().iter().zip(back.pixels()).map(|(&a, &b)| a.abs_diff(b) as u32).collect();
    let mean = diffs.iter().sum::<u32>() as f64 / diffs.len() as f64;
    let max = diffs.iter().max().copied().unwrap_or(0);
    assert!(mean < 2.0 && max < 16, "mean {mean}, max {max}");
}

#[test]
fn repeated_progressive_ac_refine_scan_is_refused() {
    let mut file = hex(YCC_440.file);
    // Find the last SOS marker (`ff da`) before EOI (`ff d9`).
    let eoi = file.len() - 2;
    let last_sos = (0..eoi).rev().find(|&i| file[i] == 0xFF && file[i + 1] == 0xDA).unwrap();
    let dup = file[last_sos..eoi].to_vec();
    file.splice(eoi..eoi, dup);
    let err = decode(&file).unwrap_err();
    assert_eq!(err, Error::Invalid("repeated or overlapping progressive scan"));
}

/// The number of components the frame of a file says it has.
fn components(file: &[u8]) -> u8 {
    file[find(file, 0xC0) + 9]
}

#[test]
fn a_grey_picture_is_written_with_one_component() {
    let pixels = (0..20 * 10).flat_map(|i| [i as u8, i as u8, i as u8, 255]).collect();
    let grey = Image::new(20, 10, pixels).unwrap();
    let file = encode(&grey, 85).unwrap();
    assert_eq!(components(&file), 1);
    let back = decode(&file).unwrap();
    assert!(back.pixels().chunks_exact(4).all(|p| p[0] == p[1] && p[1] == p[2]));
    assert_eq!(components(&encode(&gradient(20, 10), 85).unwrap()), 3);
}

#[test]
fn the_icc_profile_is_carried_through_encoding() {
    // Larger than one APP2 segment holds, so it is written in two pieces.
    let profile: Vec<u8> = (0..70_000u32).map(|i| (i * 7 % 251) as u8).collect();
    let image = gradient(8, 8).with_icc(Some(profile.clone()));
    let file = encode(&image, 75).unwrap();
    assert_eq!(file.windows(12).filter(|w| w == b"ICC_PROFILE\0").count(), 2);
    assert_eq!(decode(&file).unwrap().icc(), Some(&profile[..]));
}

#[test]
fn encoding_gives_the_same_bytes_every_time() {
    let image = gradient(33, 17);
    assert_eq!(encode(&image, 80).unwrap(), encode(&image, 80).unwrap());
}

#[test]
fn quality_scales_the_annex_k_tables_as_libjpeg_does() {
    // The first entries of the luminance table of Annex K.1, in zigzag order.
    let table = |quality| {
        let file = encode(&gradient(8, 8), quality).unwrap();
        let at = find(&file, 0xDB);
        file[at + 5..at + 5 + 64].to_vec()
    };
    assert_eq!(table(50)[..6], [16, 11, 12, 14, 12, 10]);
    // Quality 75 scales by 50%; 25 by 200%; 100 makes every entry 1.
    assert_eq!(table(75)[..6], [8, 6, 6, 7, 6, 5]);
    assert_eq!(table(25)[..6], [32, 22, 24, 28, 24, 20]);
    assert!(table(100).iter().all(|&q| q == 1));
    // Out of range qualities are the nearest; quality 1 caps entries at 255.
    assert_eq!(table(0), table(1));
    assert_eq!(table(255), table(100));
    assert!(table(1).iter().all(|&q| q == 255));
}

#[test]
fn every_truncation_of_a_file_is_truncated() {
    for fixture in [&PROGRESSIVE, &RESTARTS] {
        let file = hex(fixture.file);
        for len in 0..file.len() - 2 {
            let got = decode(&file[..len]);
            assert!(matches!(got, Err(Error::Truncated)), "{len} bytes: {got:?}");
        }
    }
}

#[test]
fn single_byte_changes_give_a_picture_or_an_error_and_never_a_panic() {
    let files: Vec<Vec<u8>> = [&YCC_420, &PROGRESSIVE, &RESTARTS, &GREY].iter().map(|f| hex(f.file)).collect();
    let mut next = noise(323);
    for i in 0..3000 {
        let mut file = files[i % files.len()].clone();
        let at = next() as usize % file.len();
        file[at] = next() as u8;
        let _ = decode(&file);
    }
}

#[test]
fn a_frame_of_65535_by_65535_is_too_large() {
    let mut file = hex(YCC_420.file);
    let sof = find(&file, 0xC0);
    file[sof + 5..sof + 9].copy_from_slice(&[0xFF; 4]);
    assert_eq!(decode(&file), Err(Error::TooLarge));
}

#[test]
fn arithmetic_coding_other_precisions_and_cmyk_are_unsupported() {
    let file = hex(YCC_420.file);
    let sof = find(&file, 0xC0);
    for (at, value) in [(sof + 1, 0xC9), (sof + 1, 0xC3), (sof + 4, 12)] {
        let mut changed = file.clone();
        changed[at] = value;
        assert!(matches!(decode(&changed), Err(Error::Unsupported(_))), "byte {at} as {value:#x}");
    }
    assert!(matches!(decode(&hex(CMYK)), Err(Error::Unsupported(_))));
}

#[test]
fn a_code_that_is_not_in_its_table_is_invalid() {
    // Sixteen 1 bits are never a code: libjpeg refuses tables that use them.
    let mut file = hex(YCC_420.file);
    let sos = find(&file, 0xDA);
    let data = sos + 2 + ((file[sos + 2] as usize) << 8 | file[sos + 3] as usize);
    file.splice(data..data, [0xFF, 0x00, 0xFF, 0x00]);
    assert_eq!(decode(&file), Err(Error::Invalid("bad Huffman code")));
}

#[test]
fn a_scan_that_uses_a_table_never_defined_is_invalid() {
    let mut file = hex(YCC_420.file);
    let sos = find(&file, 0xDA);
    file[sos + 6] = 0x33;
    assert!(matches!(decode(&file), Err(Error::Invalid(_))));
}

#[test]
fn what_jpeg_cannot_hold_is_not_written() {
    let wide = Image::new(70_000, 1, vec![255; 70_000 * 4]).unwrap();
    assert_eq!(encode(&wide, 80), None);
    let image = Image::new(1, 1, vec![1, 2, 3, 255]).unwrap();
    assert_eq!(encode(&image.clone().with_icc(Some(vec![0; 255 * 65_519 + 1])), 80), None);
    assert!(encode(&image.with_icc(Some(vec![0; 255 * 65_519])), 80).is_some());
}

// BEGIN GENERATED FIXTURES
// Written by jpeg_fixtures.py with Pillow 13.0.0; run it again rather than
// editing these by hand.

/// One component, from Pillow.
const GREY: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000100010000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effc0000b08000b00110101\
          1100ffc4001f0000010501010101010100000000000000000102030405060708090a0bffc400b51000020103030204030505\
          04040000017d01020300041105122131410613516107227114328191a1082342b1c11552d1f02433627282090a161718191a\
          25262728292a3435363738393a434445464748494a535455565758595a636465666768696a737475767778797a8384858687\
          88898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2\
          e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffda0008010100003f00ccb2f1c6b435389ed2fcc7a733a6f88ac7b8a71bc73c\
          f3cf43deba58fe306b16d71717f143667c3f61702dee60676fb64a720174c7cb80581c13ced3c8278f51ff0084f7fe98ff00\
          e44ffeb57c3de1abfbc681a66b8769150904f38e09aec348459546a1202f751ed2b231c9072067ea3b1edc7a5751fda37fff\
          003f93ff00dfc35fffd9",
    rgb: "9b9b9b959595b1b1b1b0b0b0b1b1b1bfbfbfd1d1d1aeaeaec8c8c8bdbdbdd9d9d9d6d6d6dfdfdfeeeeeed3d3d3e1e1e1e7e7\
         e7929292979797969696a7a7a7b3b3b3b9b9b9adadadadadadabababcacacac3c3c3dbdbdbd8d8d8cacacad0d0d0cbcbcbe0\
         e0e08585859191915d5d5d575757525252545454575757a8a8a8b2b2b2b7b7b7bbbbbbacacacb3b3b3b6b6b6cbcbcbdadada\
         d8d8d87e7e7e8a8a8a5050505353535959595454544848489c9c9cacacaca7a7a7a4a4a43b3b3b373737373737c6c6c6bfbf\
         bfd1d1d18080808080805454544c4c4c5555555555555c5c5c9c9c9ca1a1a19090902e2e2e3737373333333636363f3f3fbd\
         bdbdababab4d4d4d5a5a5a5c5c5c5959595555554b4b4b5252526e6e6e7474743939393f3f3f8c8c8ca4a4a4a8a8a82f2f2f\
         404040a4a4a44c4c4c5353535b5b5b6666666d6d6d7272726e6e6e6b6b6b7676764040402b2b2b8f8f8f9696968686863838\
         383131319c9c9c4343435050505454545858584e4e4e5656565959596161616c6c6c3232323b3b3b6969697474747878783c\
         3c3c3838389595954444444141414b4b4b4040404141414848485959595e5e5e6262627070703434343a3a3a373737333333\
         3232328989898d8d8d2828282626263434343131313b3b3b4444445151515050504848483f3f3f5252523c3c3c3737374242\
         426e6e6e5d5d5d6969691515151616162323232727273636363c3c3c4444443939393838383d3d3d4e4e4e5353534d4d4d5d\
         5d5d656565535353626262",
};

/// YCbCr 4:4:4, from Pillow.
const YCC_444: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000100010000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb004301050505070607\
          0e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1effc0001108000b001103011100021101031101ffc4001f00000105010101010101000000000000000001\
          02030405060708090a0bffc400b5100002010303020403050504040000017d01020300041105122131410613516107227114\
          328191a1082342b1c11552d1f02433627282090a161718191a25262728292a3435363738393a434445464748494a53545556\
          5758595a636465666768696a737475767778797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5\
          b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffc4001f010003\
          0101010101010101010000000000000102030405060708090a0bffc400b51100020102040403040705040400010277000102\
          031104052131061241510761711322328108144291a1b1c109233352f0156272d10a162434e125f11718191a262728292a35\
          363738393a434445464748494a535455565758595a636465666768696a737475767778797a82838485868788898a92939495\
          969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9ea\
          f2f3f4f5f6f7f8f9faffda000c03010002110311003f00ccb2f1c6b435389ed2fcc7a733a6f88ac7b8a71bc73cf3cf43debc\
          9c5e48f0f49c29d271a134959f2a9c969cc92e6bbd5ea93b59fbda3671f0af0ff063e1c4b130be3f967afef7e2bcb936f736\
          e5f2efadce963f8c1ac5b5c5c5fc50d99f0fd85c0b7b9819dbed929c805d31f2e0160704f3b4f209e3e9a3e1f6538ba74b01\
          5aa4a152aa5384172f2dace4bda69cedda2dbb3508cb952e69479a5865f80786a72c472de307693ebd169d3aff00c31ea3ff\
          0009effd31ff00c89ffd6af80ff57ffea5ff00f93fff00687e99feaef9fe07c3de1abfbc681a66b8769150904f38e09afdbf\
          2f8aaf83af8dabef558c24d37ad9a4dab27a249ea95ade47c565187a4a518a8e974761a422caa3509017ba8f695918e48390\
          33f51d8f6e3d2b8a598e2e970ed6e5ab2bfbaaedb6fde9462ecdddad1bd9e9bad4fd4329c8f2fad8da7889d24e4b6f96da6c\
          daeed76ec8ea3fb46fff00e7f27ffbf86be47eb389ff009fd3ff00c0e7fe67e91f55a3fc8bee3fffd9",
    rgb: "10fc130af70b23ff7e1eff4d29ff8648f9cb68ffec5dff0088ff418dee3c96ff7898ffa1b5ffaac8ffe9d9fc00e5fd45eeff\
         5200f12813e75511e65a3edf994de3ca55e1ee5cf41660ea3d73da4b92f48784ed8eb2ebf6bce2ebb9f902e4df50cce541f5\
         e78400d46511d195e61b48db1d29e7111de41421d11f3578ca785ee3948cd1a494cad4a1d00ebbcd19b3d22cc8de6fe2deaf\
         edd3bc00be9318b6d1d91519ec130af7112ee41714d00f086fb4957fbbd780acf78cc828371eda072fdf1422ffd1c2bde8ae\
         aaf3baed13a4e31e9bf8e01721de0c15eb141ce1191ce81e2e79a2d8859ff483ad1d0f21c32222d81025d61a22e72231d2e3\
         9ef9eda326008900048e2ffa152ce12017ea112ce4061be41318618b006d87220e2ee31931e9a47f91a897dbba93e21220c9\
         1c33e5f38a5a00792c1071680f798734759f3c72d2496ef05f813465744b83755a252af8002bb2a17acdc070edc27a261428\
         e90e23d8eb7690005d7312609e225ab92e51ed336a044b642a585c4b7353787361950e22e3192ed5a05a29b35f3ac85a4323\
         27eb0f2ed6f25dc3044fb4113dd12841dc2f4c2e42413f3e466d4f5b677341ba6848da9a3fff1424db1a2ae10e2be11425cd\
         0b28ccda4fe0ee47f90023b607352a1e43212a333c452a774534905537cd7422e0753d0e892116a52a470a38d3221fea2632\
         e0c925f5f22400f22e2f001e200b18281b1d582a14804818a04918d35818f56e270b78192d7d165f941e8ca41aa39016b6c5\
         10d9e32e35cc1e28f51762",
};

/// YCbCr 4:2:2, from Pillow.
const YCC_422: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000100010000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb004301050505070607\
          0e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1effc0001108000b001103012100021101031101ffc4001f00000105010101010101000000000000000001\
          02030405060708090a0bffc400b5100002010303020403050504040000017d01020300041105122131410613516107227114\
          328191a1082342b1c11552d1f02433627282090a161718191a25262728292a3435363738393a434445464748494a53545556\
          5758595a636465666768696a737475767778797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5\
          b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffc4001f010003\
          0101010101010101010000000000000102030405060708090a0bffc400b51100020102040403040705040400010277000102\
          031104052131061241510761711322328108144291a1b1c109233352f0156272d10a162434e125f11718191a262728292a35\
          363738393a434445464748494a535455565758595a636465666768696a737475767778797a82838485868788898a92939495\
          969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9ea\
          f2f3f4f5f6f7f8f9faffda000c03010002110311003f00ccb2f1c6b435389ed2fcc7a733a6f88ac7b8a71bc73cf3cf43deba\
          58fe306b16d71717f143667c3f61702dee60676fb64a720174c7cb80581c13ced3c82788c0708e131f5a787c55e9c6ca31b7\
          2ded36d462d6b6bdef2fb5cb6b68d35c187ca326c3e1307532b87bca92757e3d66a29cdfbda77b72fba7a8ff00c27bff004c\
          7ff227ff005a8af93ff57ffea5ff00f93fff00687e91feaef9fe07c3de1abfbc681a66b8769150904f38e09aec348459546a\
          1202f751ed2b231c9072067ea3b1edc7a57ed32c455a187f6b4a4d4a54aa49bbeeedbbf4b69dba58e2e12cb70b89e48d5826\
          94a2d7cbfaf9f53a8fed1bff00f9fc9ffefe1a2be2beb389ff009fd3ff00c0e7fe67ee1f55a3fc8bee3fffd9",
    rgb: "08ff0a03f81521ff5325ff7030fa8c4bff966fff885beb4b82ff5181f346a4ff74acfa8cc7f3b4dfffabc2f93cd6ff2ce8ff\
         4806e55810e66019df6633e79044e7c855ecb95ae85864e83d62e05888f78e8aea91b1f9b0c2ecaac2dc81cdea52d2e243ef\
         ed7401c9814fb5859c433de2192bee0d1bdc1a1ba63922bea47f92c69f86d59c9cd7799ec64bb3cb37bdcb3ad3d96de5e197\
         ead7af00b7a155a396aa292ef00d1eec1827c7212d872c31b0929a9dafc78aafc98cacb9233e6d1a2faf2529b1cdb8fdd7ae\
         d6f0bcec17a6ce598bb0af2848e1091ed91c20bd29279b4141b8918a9ea7887e95a71a21a51f22df1423d81b26cd372cb6ce\
         abebdca061007e283f6f33af3a30e7192de71329cf1219b32e0fa55a45776d8f2735803533988d7ae3b191e4ae96f81721b7\
         3830a9d58e9600754a0a765c1f75762f76a43176de4279cc5a7a656174546178a42b3a991c1e97927ce8b67fb69f71af262c\
         a827219dcd7db80066780767972b55bb4354a441574253602a5f5a47675b716465a52b2875422f6789557cb9526db0578f34\
         2bac3222b9d069de0d47c51043b8274bab2541822f455a41475d604b8c6c48ac7147c57157ec1924cc112fdf0e2cd81f20ca\
         480db7c254ffe04dfd003072092a5d3730423f283c3e316645358e5938ba6c31a58328547b20417138874424a32f1ecf5120\
         c9bb3da1d02456eb2f3e0d19150f16281d1c562718773c1f9d501da86d1ca7720e807e104d86154d8c25808f25a19018adb3\
         23a7d92870db1143f11a5d",
};

/// YCbCr 4:2:0, from Pillow.
const YCC_420: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000100010000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb004301050505070607\
          0e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1effc0001108000b001103012200021101031101ffc4001f00000105010101010101000000000000000001\
          02030405060708090a0bffc400b5100002010303020403050504040000017d01020300041105122131410613516107227114\
          328191a1082342b1c11552d1f02433627282090a161718191a25262728292a3435363738393a434445464748494a53545556\
          5758595a636465666768696a737475767778797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5\
          b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffc4001f010003\
          0101010101010101010000000000000102030405060708090a0bffc400b51100020102040403040705040400010277000102\
          031104052131061241510761711322328108144291a1b1c109233352f0156272d10a162434e125f11718191a262728292a35\
          363738393a434445464748494a535455565758595a636465666768696a737475767778797a82838485868788898a92939495\
          969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9ea\
          f2f3f4f5f6f7f8f9faffda000c03010002110311003f00ccb2f1c6b435389ed2fcc7a733a6f88ac7b8a71bc73cf3cf43deba\
          58fe306b16d71717f143667c3f61702dee60676fb64a720174c7cb80581c13ced3c8278f9bfc357f78d034cd70ed22a1209e\
          71c135d86908b2a8d42405eea3da56463920e40cfd4763db8f4af6e870e659454aae221cf0941c926b68c6edc559c6dccae9\
          2d5477f7ba7764bc391cc2961e9d1a74e9ba6942f18f2f3689734f7e69756f4e6d7547d63ff09eff00d31ffc89ff00d6a2be\
          76fed1bfff009fc9ff00efe1a2be3ffb0f07fd469fff00207eb9fea4e1bcbf13ffd9",
    rgb: "0cfc2109f0322cfe7f33f39e3eecb15df5aa84ff7e6ce54289fb657fed66a1ff8fabf898cbf3aae3ffa4c1f457d3ff51eafe\
         6706ea3d1ee34e45c8686eca8b81cfa58bd69b83d1617fd65373d6618ff48a8fe989b4f9a8c6e9afc2da90c5ea69c5e556e8\
         ef7d00cb7a40be7e765836a439279e34268f3f24705619a0b77188cd9782d6a590d79d8dc28ea5bea1b3bd9bccd691e4e19a\
         ecd6ad04b79753a58ea02f29e31517e51e1bc725188b3011b0997a90b9b176bbc07ab5bb1e4650293a4e363449ccc2cbd0b8\
         b8f3c4be15b29355967ea73228dc0f0ae31a10ce2413b03c25c38d8193a4b4659ace01328f13369e212c85302a82402d96cf\
         aaefdc99890077642d6f638c474cb73037b42c2ca2281d98381f9460556c7296193a8b1c39b77182ff9e97f4a997fa2b19a9\
         4d2899dc8b94006d6c176b763f618660618d7067847f6c6e866a457c67526f70a62f38971e1f899280d6b185a99c74a62d28\
         a8311c9fd37aba07577a17628a2062962b62982b5681425a725a59576b5b68725ea33521843e29907357ae8f60969063a43f\
         27a3491ba1d86ac31a489d1d448f324e802c426b2f426a3d447a5d4a9c7047a37f489b8b55b33b1d973725af3421b13d17a8\
         550d95c75cd0e858af0b267d1023702a2f692d2a6135337444368d5f38af6c31a77229786920716d33ac4a1cba3d16d55a1b\
         ceb33db8bf247fdb2c7b00183e0715462018612b15773c209949229f6026965f1b72631c546f1d5b8c238c9121b48118d59f\
         25cecd2b80d11548e91d62",
};

/// Progressive 4:2:0 with optimised tables, from Pillow.
const PROGRESSIVE: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000100010000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb004301050505070607\
          0e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1effc2001108000b001103012200021101031101ffc4001700000301000000000000000000000000000005\
          0704ffc40017010003010000000000000000000000000003040506ffda000c03010002100310000001cace6ee1d3d609d91f\
          5dffc4001d100001040203000000000000000000000002000304130105111421ffda000801010001050209cf598dc3c25df5\
          18cf86bd561affc400201100010205050000000000000000000000020001030405112112155161b1ffda0008010301013f01\
          92a734c0c310111d38c35afdbf2fead921afffc4002211000102030900000000000000000000000102110003410405143161\
          81a1d1f0ffda0008010201013f0145dd6643aa607043ec294cf8d630327c13d47fffc4002310000102040603000000000000\
          00000000010002111221320313143141425191a1ffda0008010100063f0212be187e289cf019a763a570ee56df5466aacc37\
          0e55e7daffc4001c10010100020203000000000000000000000111004110213171a1ffda0008010100013f21a6b8962a6f3b\
          02915f61adfce129b483083c928b857fffda000c030100020003000000108b2fffc4001c1101000201050000000000000000\
          0000000100214111315171a1ffda0008010301013f10520035e0032f22d6eb274fb3ffc40019110101000301000000000000\
          0000000000011100213161ffda0008010201013f103aae8139451188a06cebc607ffc4001d10010002020203000000000000\
          00000000011121004131f15171f0ffda0008010100013f1023f95f22b1bbbbe1de2260a5a6418f808616e562d7d74c721145\
          b8a5c340cc2251909f669d578cef59ffd9",
    rgb: "0cfc2109f0322cfe7f33f39e3eecb15df5aa84ff7e6ce54289fb657fed66a1ff8fabf898cbf3aae3ffa4c1f457d3ff51eafe\
         6706ea3d1ee34e45c8686eca8b81cfa58bd69b83d1617fd65373d6618ff48a8fe989b4f9a8c6e9afc2da90c5ea69c5e556e8\
         ef7d00cb7a40be7e765836a439279e34268f3f24705619a0b77188cd9782d6a590d79d8dc28ea5bea1b3bd9bccd691e4e19a\
         ecd6ad04b79753a58ea02f29e31517e51e1bc725188b3011b0997a90b9b176bbc07ab5bb1e4650293a4e363449ccc2cbd0b8\
         b8f3c4be15b29355967ea73228dc0f0ae31a10ce2413b03c25c38d8193a4b4659ace01328f13369e212c85302a82402d96cf\
         aaefdc99890077642d6f638c474cb73037b42c2ca2281d98381f9460556c7296193a8b1c39b77182ff9e97f4a997fa2b19a9\
         4d2899dc8b94006d6c176b763f618660618d7067847f6c6e866a457c67526f70a62f38971e1f899280d6b185a99c74a62d28\
         a8311c9fd37aba07577a17628a2062962b62982b5681425a725a59576b5b68725ea33521843e29907357ae8f60969063a43f\
         27a3491ba1d86ac31a489d1d448f324e802c426b2f426a3d447a5d4a9c7047a37f489b8b55b33b1d973725af3421b13d17a8\
         550d95c75cd0e858af0b267d1023702a2f692d2a6135337444368d5f38af6c31a77229786920716d33ac4a1cba3d16d55a1b\
         ceb33db8bf247fdb2c7b00183e0715462018612b15773c209949229f6026965f1b72631c546f1d5b8c238c9121b48118d59f\
         25cecd2b80d11548e91d62",
};

/// 4:4:4 with a restart marker after every MCU (RST0 to RST4), from Pillow.
const RESTARTS: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000100010000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb004301050505070607\
          0e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1effc0001108000b001103011100021101031101ffc4001f00000105010101010101000000000000000001\
          02030405060708090a0bffc400b5100002010303020403050504040000017d01020300041105122131410613516107227114\
          328191a1082342b1c11552d1f02433627282090a161718191a25262728292a3435363738393a434445464748494a53545556\
          5758595a636465666768696a737475767778797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5\
          b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffc4001f010003\
          0101010101010101010000000000000102030405060708090a0bffc400b51100020102040403040705040400010277000102\
          031104052131061241510761711322328108144291a1b1c109233352f0156272d10a162434e125f11718191a262728292a35\
          363738393a434445464748494a535455565758595a636465666768696a737475767778797a82838485868788898a92939495\
          969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9ea\
          f2f3f4f5f6f7f8f9faffdd00040001ffda000c03010002110311003f00ccb2f1c6b435389ed2fcc7a733a6f88ac7b8a71bc7\
          3cf3cf43debc9c5e48f0f49c29d271a134959f2a9c969cc92e6bbd5ea93b59fbda3671f0af0ff063e1c4b130be3f967afef7\
          e2bcb936f736e5f2efadcfffd0d28fe306b16d71717f143667c3f61702dee60676fb64a720174c7cb80581c13ced3c8278f4\
          23e1f6538ba74b015aa4a152aa5384172f2dace4bda69cedda2dbb3508cb952e69479a5e665f80786a72c472de307693ebd1\
          69d3affc31ffd1f63ff84f7fe98ffe44ff00eb57c87fabff00f52fff00c9ff00fb43ee7fd5df3fc0ffd2f01f0d5fde340d33\
          5c3b48a848279c704d7e8197c557c1d7c6d5f7aac61269bd6cd26d593d124f54ad6f234ca30f494a3151d2e8ffd3f31d2116\
          551a8480bdd47b4ac8c7241c819fa8ec7b71e95f672cc7174b876b72d595fdd576db7ef4a31766eed68decf4dd6a7ea994e4\
          797d6c6d3c44e92725b7cb6d366d776bb7647fffd4e67fb46fff00e7f27ffbf86b5face27fe7f4ff00f039ff0099fd39f55a\
          3fc8bee3ffd9",
    rgb: "10fc130af70b23ff7e1eff4d29ff8648f9cb68ffec5dff0088ff418dee3c96ff7898ffa1b5ffaac8ffe9d9fc00e5fd45eeff\
         5200f12813e75511e65a3edf994de3ca55e1ee5cf41660ea3d73da4b92f48784ed8eb2ebf6bce2ebb9f902e4df50cce541f5\
         e78400d46511d195e61b48db1d29e7111de41421d11f3578ca785ee3948cd1a494cad4a1d00ebbcd19b3d22cc8de6fe2deaf\
         edd3bc00be9318b6d1d91519ec130af7112ee41714d00f086fb4957fbbd780acf78cc828371eda072fdf1422ffd1c2bde8ae\
         aaf3baed13a4e31e9bf8e01721de0c15eb141ce1191ce81e2e79a2d8859ff483ad1d0f21c32222d81025d61a22e72231d2e3\
         9ef9eda326008900048e2ffa152ce12017ea112ce4061be41318618b006d87220e2ee31931e9a47f91a897dbba93e21220c9\
         1c33e5f38a5a00792c1071680f798734759f3c72d2496ef05f813465744b83755a252af8002bb2a17acdc070edc27a261428\
         e90e23d8eb7690005d7312609e225ab92e51ed336a044b642a585c4b7353787361950e22e3192ed5a05a29b35f3ac85a4323\
         27eb0f2ed6f25dc3044fb4113dd12841dc2f4c2e42413f3e466d4f5b677341ba6848da9a3fff1424db1a2ae10e2be11425cd\
         0b28ccda4fe0ee47f90023b607352a1e43212a333c452a774534905537cd7422e0753d0e892116a52a470a38d3221fea2632\
         e0c925f5f22400f22e2f001e200b18281b1d582a14804818a04918d35818f56e270b78192d7d165f941e8ca41aa39016b6c5\
         10d9e32e35cc1e28f51762",
};

/// RGB, not YCbCr, as an Adobe APP14 transform of 0 says, from Pillow.
const ADOBE_RGB: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffee000e41646f626500640000000000ffdb0043000302020302020303030304030304050805050404050a070706080c\
          0a0c0c0b0a0b0b0d0e12100d0e110e0b0b1016101113141515150c0f171816141812141514ffc0001108000b001103521100\
          471100421100ffc4001f0000010501010101010100000000000000000102030405060708090a0bffc400b510000201030302\
          0403050504040000017d01020300041105122131410613516107227114328191a1082342b1c11552d1f02433627282090a16\
          1718191a25262728292a3435363738393a434445464748494a535455565758595a636465666768696a737475767778797a83\
          8485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8\
          d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffda000c03520047004200003f00e0ff00657ff867cff866eb0fed3f\
          f92b3f61bddfff00210ff8f8f326fb37ddfdc7dcf27dbfbdce6a2f16fed7ff001de4f8f505c687e26f27e1a0bfb2692d3658\
          1cdb058bed2373af9dc912f7cf3f2f6af1fd7a0f1478497ec9e1fd3750f0f7c1ad6c5a40fa55c26996dacea16a3eceb7b143\
          1f9be74b97760cb1b95f2e4c485519abadf017ed17e23f025beb3e338348d2ee7e1bf853534d2b5a8649241ac4cfe6471bcb\
          6c07ee76ab4e842b905823659370dbd7eb3ff0512f185aeb57faa5941a6bf8334abbfb0ddc134927f69dc30215a58707cb0a\
          0ba90adcb046c95dc36fd5d61f083c09e25b5d0bc17aaebb37876c35816d7f61e09b336fe64d6e82596392f542999dc88657\
          6cbadb2489146be64918965fd3aaf52ff86d2ffa7fff00c7eb8afeccff00ab71ff00cb9bff00b86bf02ff676ff00975fc2bf\
          21ff00e12dd63fe82137e62b90fd9ff56bcf167c2bf1dfc47d6ee1f59f1a69be19d4afec753d43f7ff00659238269e358a27\
          cc6912cac596155118c90170715fa15f043e0b7827c43e3cd1bc67a97876d6efc4960d1bdbdec85b0ae8084731e7633ae46d\
          7652cbb508236ae207d7afe4b813b5cb34c083bc819c8e9dabacd17e2378af4cfd8a7c65ab45e26d5e6d5e38ec628f52bbbe\
          96e2ea259ef2dade4d9348ccea7ca7600820a13b976b60d7dd553ffc25bac7fd0426fcc579cffc2c9f1c7fd140f19ffe14d7\
          ff00fc7abfffd9",
    rgb: "00ff000dff211dfd4c2ffd6c3bfe974bffb85bffe268fe0178ff2b83ff4997fe76a3ff94b8ffbec2fedfd0ff07e3ff2af0ff\
         5000e53813ea5920e37d2bf2a93ee9c247e4f25ee40f68ed3b7be45788ed819be9aa9be2cfb4ede9c7ec1bd2e33ae0eb64f0\
         e88502d1690ccf8ae21923e70e1ce6101ee81a21e4181768cd6d75d19383d4be91cfd6b0d900b7ca2ebecf49cfd770e1d093\
         f0d0b900bc9d12bbd1e61517e4171de81220e41218e7142569ba9f7bbec785b6ea97b6140c27df0f2ddc1a21d7d1bda4e1b4\
         ccf0bbf000a0d2129ff4e6121ce4161ae81526e41320e7181b69a4d975a3fb8ca01c172fe21224d8172dd2102ae41326d9e6\
         a4fff0a223028e0a0c9030e21225e70e21e61712e8141fe40f1f688a097990301027de0e22dca98da6b689c8c089e9162bdc\
         1429daf08d5a00753d1370612076862b77a53e73db4771f55e801e6873457a716a1628d91732daa074d6b977f1c6791d0c29\
         e51825ddf0758e005d710d60961d5fc22f5ce23b5e084b5f2a5b5e52685b73775f9d1528d41524dfa5600ab06035c258551d\
         2bd80d26d9f05ec30047a90f47cf1f47f52d47193c47394b47645a47896947a87447d38c44f5112fd91624db192cdd0b27e0\
         112bd8e344d7f047f80030de0f30001f30222d304c3c30734b30975a30ba6930e27a340386352d982a4f0f25dd122bd71a26\
         ddd926e1e13708f0302d0019130f19391f195a2d19883c19a64b19c65a19ef6919187b1639861963931884a218aabc1ad0bb\
         17f6cf161cdd1b39f01962",
};

/// 4:2:0 with a 400-byte ICC profile (bytes 0 to 199 twice), from Pillow.
const WITH_ICC: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000100010000ffe201a04943435f50524f46494c45000101000102030405060708090a0b\
          0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d\
          3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f\
          707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1\
          a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7000102030405060708090a0b\
          0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d\
          3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f\
          707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1\
          a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7ffdb00430005030404040305\
          04040405050506070c08070707070f0b0b090c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224\
          221e241c1e1f1effdb0043010505050706070e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1effc0001108000b001103012200021101031101ffc4001f00\
          00010501010101010100000000000000000102030405060708090a0bffc400b5100002010303020403050504040000017d01\
          020300041105122131410613516107227114328191a1082342b1c11552d1f02433627282090a161718191a25262728292a34\
          35363738393a434445464748494a535455565758595a636465666768696a737475767778797a838485868788898a92939495\
          969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9\
          eaf1f2f3f4f5f6f7f8f9faffc4001f0100030101010101010101010000000000000102030405060708090a0bffc400b51100\
          020102040403040705040400010277000102031104052131061241510761711322328108144291a1b1c109233352f0156272\
          d10a162434e125f11718191a262728292a35363738393a434445464748494a535455565758595a636465666768696a737475\
          767778797a82838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9ca\
          d2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9eaf2f3f4f5f6f7f8f9faffda000c03010002110311003f00ccb2f1c6b435389ed2\
          fcc7a733a6f88ac7b8a71bc73cf3cf43deba58fe306b16d71717f143667c3f61702dee60676fb64a720174c7cb80581c13ce\
          d3c8278f9bfc357f78d034cd70ed22a1209e71c135d86908b2a8d42405eea3da56463920e40cfd4763db8f4af6e870e65945\
          4aae221cf0941c926b68c6edc559c6dccae92d5477f7ba7764bc391cc2961e9d1a74e9ba6942f18f2f3689734f7e69756f4e\
          6d7547d63ff09eff00d31ffc89ff00d6a2be76fed1bfff009fc9ff00efe1a2be3ffb0f07fd469fff00207eb9fea4e1bcbf13\
          ffd9",
    rgb: "0cfc2109f0322cfe7f33f39e3eecb15df5aa84ff7e6ce54289fb657fed66a1ff8fabf898cbf3aae3ffa4c1f457d3ff51eafe\
         6706ea3d1ee34e45c8686eca8b81cfa58bd69b83d1617fd65373d6618ff48a8fe989b4f9a8c6e9afc2da90c5ea69c5e556e8\
         ef7d00cb7a40be7e765836a439279e34268f3f24705619a0b77188cd9782d6a590d79d8dc28ea5bea1b3bd9bccd691e4e19a\
         ecd6ad04b79753a58ea02f29e31517e51e1bc725188b3011b0997a90b9b176bbc07ab5bb1e4650293a4e363449ccc2cbd0b8\
         b8f3c4be15b29355967ea73228dc0f0ae31a10ce2413b03c25c38d8193a4b4659ace01328f13369e212c85302a82402d96cf\
         aaefdc99890077642d6f638c474cb73037b42c2ca2281d98381f9460556c7296193a8b1c39b77182ff9e97f4a997fa2b19a9\
         4d2899dc8b94006d6c176b763f618660618d7067847f6c6e866a457c67526f70a62f38971e1f899280d6b185a99c74a62d28\
         a8311c9fd37aba07577a17628a2062962b62982b5681425a725a59576b5b68725ea33521843e29907357ae8f60969063a43f\
         27a3491ba1d86ac31a489d1d448f324e802c426b2f426a3d447a5d4a9c7047a37f489b8b55b33b1d973725af3421b13d17a8\
         550d95c75cd0e858af0b267d1023702a2f692d2a6135337444368d5f38af6c31a77229786920716d33ac4a1cba3d16d55a1b\
         ceb33db8bf247fdb2c7b00183e0715462018612b15773c209949229f6026965f1b72631c546f1d5b8c238c9121b48118d59f\
         25cecd2b80d11548e91d62",
};

/// EXIF orientation 6 (turn 90 degrees clockwise to show), from Pillow.
const ROTATED: Fixture = Fixture {
    width: 11,
    height: 17,
    file: "ffd8ffe000104a46494600010100000100010000ffe100224578696600004d4d002a00000008000101120003000000010006\
          000000000000ffdb0043000503040404030504040405050506070c08070707070f0b0b090c110f1212110f111113161c1713\
          141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb0043010505050706070e08080e1e1411141e1e1e1e1e1e\
          1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1effc000110800\
          0b001103012200021101031101ffc4001f0000010501010101010100000000000000000102030405060708090a0bffc400b5\
          100002010303020403050504040000017d01020300041105122131410613516107227114328191a1082342b1c11552d1f024\
          33627282090a161718191a25262728292a3435363738393a434445464748494a535455565758595a636465666768696a7374\
          75767778797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9ca\
          d2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffc4001f0100030101010101010101010000000000\
          000102030405060708090a0bffc400b511000201020404030407050404000102770001020311040521310612415107617113\
          22328108144291a1b1c109233352f0156272d10a162434e125f11718191a262728292a35363738393a434445464748494a53\
          5455565758595a636465666768696a737475767778797a82838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aa\
          b2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9eaf2f3f4f5f6f7f8f9faffda000c03\
          010002110311003f00ccb2f1c6b435389ed2fcc7a733a6f88ac7b8a71bc73cf3cf43deba58fe306b16d71717f143667c3f61\
          702dee60676fb64a720174c7cb80581c13ced3c8278f9bfc357f78d034cd70ed22a1209e71c135d86908b2a8d42405eea3da\
          56463920e40cfd4763db8f4af6e870e659454aae221cf0941c926b68c6edc559c6dccae92d5477f7ba7764bc391cc2961e9d\
          1a74e9ba6942f18f2f3689734f7e69756f4e6d7547d63ff09eff00d31ffc89ff00d6a2be76fed1bfff009fc9ff00efe1a2be\
          3ffb0f07fd469fff00207eb9fea4e1bcbf13ffd9",
    rgb: "00183e0b267d1a489d07577a006d6c00776415b29304b79700cb7a06ea3d0cfc210715461023701d448f17628a176b762d6f\
         6355967e53a58e40be7e1ee34e09f0322018612a2f69324e802062963f61868c474ca73228a02f2976583645c8682cfe7f2b\
         15772d2a612c426b2b629860618db73037dc0f0ae31517a439276eca8b33f39e3c20993533742f426a2b5681706784b42c2c\
         e31a10e51e1b9e342681cfa53eecb149229f44368d3d447a425a727f6c6ea2281dce2413c725188f3f248bd69b5df5aa6026\
         965f38af5d4a9c5a5957866a4598381fb03c258b301170561983d16184ff7e5f1b726c31a77047a36b5b687c6752946055c3\
         8d81b0997aa0b7717fd6536ce542631c547229787f489b725ea36f70a66c729693a4b490b9b188cd9773d66189fb656f1d5b\
         6920718b55b33521842f3897193a8b659ace76bbc082d6a58ff48a7fed668c238c6d33ac3b1d973e29901e1f891c39b70132\
         8f7ab5bb90d79d8fe989a1ff8f9121b44a1cba3725af7357ae9280d67182ff13369e1e46508dc28eb4f9a8abf8988118d53d\
         16d53421b18f6096b185a99e97f4212c85293a4ea5bea1c6e9afcbf3aa9f25ce5a1bce3d17a89063a49c74a6a997fa302a82\
         363449b3bd9bc2da90e3ffa4cd2b80b33db8550d953f27a32d28a82b19a9402d96ccc2cbccd691c5ea69c1f457d11548bf24\
         7fc75cd0491ba1311c9f4d2899cfaaefd0b8b8e4e19ac5e556d3ff51e91d62db2c7be858afd86ac3d37abadc8b94dc9989f3\
         c4beecd6ade8ef7deafe67",
};

/// YCbCr 4:1:1 (luma 4x1), from ImageMagick.
const YCC_411: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000000000000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb004301050505070607\
          0e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1effc0001108000b001103014100021101031101ffc4001800000203000000000000000000000000000006\
          050708ffc4002b100001030302030705000000000000000001020304001121051206314107141516225154637193a3e1ffc4\
          00160101010100000000000000000000000000050607ffc40023110001030304020300000000000000000001021121030431\
          0005061232417181c1ffda000c03010002110311003f008c83c71ad0d4da5c49e5bd394b6f7b452dee28c6e19ce73c8f5a65\
          6fb60d62348913da6619e1f81204792c296aef8e9b80568b7a6c0a81b139da720916b47cfbf47f67f28a1b71e31493469d54\
          db9a8a57604381d424b0c0549979861a578e6c564b4ad1621a90086ce4a67ca72ff91ac3dc353e62985bca90b538941209cd\
          b99a70d1d0975235072eb94deddae28dc83702ff0071d0f4c7b534788cff0098ff00e43455c6f1715d25084d4500cf0a2320\
          3e08f73f2e7d9d69fc0ec6dc6dfdfa072cff004edaffd9",
    rgb: "02f63206fa361aff4a15ff4551f57c5cff8766ff914df1788afa6a81f16199ff799aff7ac3ff60d7ff74b9f756c8ff65fff8\
         4d12dd4e1de85917e25325f06155f08b59f48f49e47f4fea857ccf8195e89a98eb9da3f6a8ceff67b4e54dc3f45cb8e951f2\
         e59687896294966f5f613a5a5c35aa2b34ad2e37af3039ff828b98c686a2d0909dcb8b99c7879aca43aada53b5e55ec9f972\
         fbccba90786e998177624a40664e44b03235ac2e31a32528f4767999b5b991adb193afb32440442b308e272c8ababfffb0b5\
         fff4baea956bb39268b0693f87633981b22838b42a3abd3343fa70808d9fdd7b8dcb1c2e6c2032702824b92622b7322ec3ae\
         aaffdcaa2f644c0c725a1a745c1c705818cc2711c21d07c8230de43f29626cc12c368b283287828ce19192fea1a2ff1e1f8b\
         3435a1f18b5a05657311717f1575831e7e8c547c84567e864e767e5179816569ee2a2eb31f23a8777bffa191d28474b54030\
         71342465f47097064d8b1d64a219609e1a619f525a33565e37525a33646c456460bf2c2887312d8c6460bf7d5ebc8566c445\
         2684442583ff55be1b48af1340a7224fb61340a73b3d6346486e515379585a805946ff6956ff2e1bd7311eda391cb2381bb1\
         371ab08c6ffffc42eb172a551225502336611d305b4c1e9b592ba86133b06234b166364460303e7343515b2b39660a9b7317\
         a8a044d58c30c1f12e32141333100f2f22214123224254158a5e1f9461229758198e7e0d4b851452962563992866a91285bb\
         2497c22b9eaf188bf91175",
};

/// YCbCr 4:4:0 (luma 1x2), progressive, from ImageMagick.
const YCC_440: Fixture = Fixture {
    width: 17,
    height: 11,
    file: "ffd8ffe000104a46494600010100000000000000ffdb0043000503040404030504040405050506070c08070707070f0b0b09\
          0c110f1212110f111113161c1713141a1511111821181a1d1d1f1f1f13172224221e241c1e1f1effdb004301050505070607\
          0e08080e1e1411141e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e\
          1e1e1e1e1e1e1e1effc2001108000b001103011200021101031101ffc4001600010101000000000000000000000000000706\
          04ffc4001801000203000000000000000000000000000205030406ffda000c03010002100310000001cb15685223e764b076\
          8f4bffc4001d100001040203000000000000000000000002000304130105111421ffda000801010001050209cf598dc3c25d\
          f518cf867d561affc4002511000003040b0000000000000000000000010203000405e111121314152122616271b1ffda0008\
          010301013f0187a29a6ef77b220f2abab3dfc67681984d41043b94db044dbfffc40025110001020307050000000000000000\
          00000102030011140405132131519161b1d1e1f0ffda0008010201013f0117436eb6a5a0c92076e9ee28ec34d88b6e691a8d\
          cf3971142cfc13e23fffc4002210000103030305000000000000000000000100022111123203131431414291a1ffda000801\
          0100063f0216be9a71109cf019c763ad70f32ba7d55ba56e1c877599f6bfffc4001c10010100020203000000000000000000\
          000111004110213171a1ffda0008010100013f21b6b8d454de760522bec35bf9c2536906007925170affda000c0301000200\
          0300000010a1bfffc4001f11000300010305000000000000000000000111210031415161718191a1ffda0008010301013f10\
          19398866a1b6d874a0038c1c10faa0f0be9aecb3b3f73fffc4001a1101010100030100000000000000000000011121103141\
          61ffda0008010201013f10b700521105924d0f7b3f360c8030f48220349eb07b5e23ffc4001d100100020202030000000000\
          0000000000011121003141f15171f0ffda0008010100013f1003f95722b0bbbbd3ce2260a5a6418f410c2dcac523eba63988\
          a2dc6dc1525c0946427d9c3c578cef59ffd9",
    rgb: "0cfb0213f14624ff6f31f07f3ff4ad58f2d86cff886af5147bff5e84f255a3ff879affadb5efe3e3ff99d9f024e8fc45f2f9\
         6d04ed2216e86950c35e6cc77782d5a18fcfbe86c8706aeb366ade618ef07f9ced879df7b1bdeee8b8d78bdeeb46cfdf4bf1\
         e98400d2660fd0a3a53e37a43a24a63120a23433a6372c67d47781cd9f8ad4bb96ce8d88cb9f93b6b8afc3b8d4d075dee796\
         f1d1b800bf8711bab5df0e2de4151ff1161ce2161fd60d2068ba8c8bbcb681b0ca8cb1ba1d44412a3a5b2e2f68cec5c8bfbd\
         c0fbc1b610b8851ca999e41421e00e17ef0f1aea141ced21227fad8886aea3808fb61329a02c2e692f2c7d381e993333a1bc\
         abffea9a5f007c53097e76b9333eba294ac52433b81b30ba2a106378595e7e7330377d1c29daa181cca58de5c094ff1619be\
         332ec8f18a5d0076550d737f5059766257a680697388638e836b2d6d73576381791f36aa151edbb2719bb68abda26f802829\
         cf0628c7f07391005f6a1b6b861d6094295a9f3e5a6848558a485b476c6165686c752027ab2b22d58c5491875ea28f6e8336\
         20cd2c28b1f362a70354af134b6c2a4f9d224a493d3f544b44775649a56d4d8c7a50767f59ca3e1aae2a2ca72f23ad1f2ba3\
         4a0dc4d55ab4f8549b002b93052c4b232f851b37383b306852348c5a2edd6f37807a275d67207c7a2eac3326be3c18c0362a\
         e2ae3ed1d91e55e329740a134a001b2c211b611423682d2698551bbf5a14f16d1e3b820d44751a5f9a1b8c8126b2851bb38c\
         28fad22d69db1137ee1969",
};

/// Four components (CMYK), from Pillow.
const CMYK: &str = "ffd8ffee000e41646f626500640000000000ffdb0043000302020302020303030304030304050805050404050a070706080c\
    0a0c0c0b0a0b0b0d0e12100d0e110e0b0b1016101113141515150c0f171816141812141514ffc00014080008000804431100\
    4d11005911004b1100ffc4001f0000010501010101010100000000000000000102030405060708090a0bffc400b510000201\
    0303020403050504040000017d01020300041105122131410613516107227114328191a1082342b1c11552d1f02433627282\
    090a161718191a25262728292a3435363738393a434445464748494a535455565758595a636465666768696a737475767778\
    797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5\
    d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffda000e0443004d0059004b00003f00fd38afd1dafd03afba\
    2bffd9";

/// A 4x3 picture at quality 100, 4:4:4, from Pillow, to which the tests add
/// EXIF segments.
const SMALL: &str = "ffd8ffe000104a46494600010100000100010000ffdb00430001010101010101010101010101010101010101010101010101\
    010101010101010101010101010101010101010101010101010101010101010101010101010101ffdb004301010101010101\
    0101010101010101010101010101010101010101010101010101010101010101010101010101010101010101010101010101\
    0101010101010101ffc00011080003000403011100021101031101ffc4001f00000105010101010101000000000000000001\
    02030405060708090a0bffc400b5100002010303020403050504040000017d01020300041105122131410613516107227114\
    328191a1082342b1c11552d1f02433627282090a161718191a25262728292a3435363738393a434445464748494a53545556\
    5758595a636465666768696a737475767778797a838485868788898a92939495969798999aa2a3a4a5a6a7a8a9aab2b3b4b5\
    b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae1e2e3e4e5e6e7e8e9eaf1f2f3f4f5f6f7f8f9faffc4001f010003\
    0101010101010101010000000000000102030405060708090a0bffc400b51100020102040403040705040400010277000102\
    031104052131061241510761711322328108144291a1b1c109233352f0156272d10a162434e125f11718191a262728292a35\
    363738393a434445464748494a535455565758595a636465666768696a737475767778797a82838485868788898a92939495\
    969798999aa2a3a4a5a6a7a8a9aab2b3b4b5b6b7b8b9bac2c3c4c5c6c7c8c9cad2d3d4d5d6d7d8d9dae2e3e4e5e6e7e8e9ea\
    f2f3f4f5f6f7f8f9faffda000c03010002110311003f00fa1fe06fec79fb31ff00c2b9d17fe2cc783790c7fe3d6eff00e794\
    1ff4f75fe6d7d24bf6907d39bfe22cf107fc74c7893f63fe63b2ff00f9fd89ff00a971f0df41afa4678e0be8e5c1bff1b2b8\
    8ffe5eff00cbec3ffd0360bfea18ffd9";

/// The size and pixels Pillow shows for SMALL with each EXIF orientation 1 to 8.
const SMALL_ORIENTED: [(u32, u32, &str); 8] = [
    (4, 3, "0100fe3c00eb7800d6b400c30064af3c659b796387b5647300c85e3cc84b79c837b3c823"),
    (4, 3, "b400c37800d63c00eb0100feb564737963873c659b0064afb3c82379c8373cc84b00c85e"),
    (4, 3, "b3c82379c8373cc84b00c85eb564737963873c659b0064afb400c37800d63c00eb0100fe"),
    (4, 3, "00c85e3cc84b79c837b3c8230064af3c659b796387b564730100fe3c00eb7800d6b400c3"),
    (3, 4, "0100fe0064af00c85e3c00eb3c659b3cc84b7800d679638779c837b400c3b56473b3c823"),
    (3, 4, "00c85e0064af0100fe3cc84b3c659b3c00eb79c8377963877800d6b3c823b56473b400c3"),
    (3, 4, "b3c823b56473b400c379c8377963877800d63cc84b3c659b3c00eb00c85e0064af0100fe"),
    (3, 4, "b400c3b56473b3c8237800d679638779c8373c00eb3c659b3cc84b0100fe0064af00c85e"),
];
// END GENERATED FIXTURES
