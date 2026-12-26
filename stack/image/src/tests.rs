use crate::resize::height_for;
use crate::{Error, Format, Image, MAX_PIXELS, decode, jpeg, png, resize};

fn picture(width: u32, height: u32, pixels: impl Fn(u32, u32) -> [u8; 4]) -> Image {
    let bytes = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| pixels(x, y)).collect();
    Image::new(width, height, bytes).unwrap()
}

#[test]
fn a_picture_has_four_bytes_for_each_pixel_and_a_size_within_the_limit() {
    assert!(Image::new(2, 2, vec![0; 16]).is_some());
    assert!(Image::new(2, 2, vec![0; 15]).is_none());
    assert!(Image::new(0, 2, Vec::new()).is_none());
    assert!(Image::new(8192, 8193, Vec::new()).is_none());
    assert_eq!(8192 * 8192, MAX_PIXELS);
    let image = Image::new(1, 1, vec![1, 2, 3, 255]).unwrap();
    assert!(image.is_opaque());
    assert!(!Image::new(1, 1, vec![1, 2, 3, 254]).unwrap().is_opaque());
}

#[test]
fn a_file_is_read_by_its_first_bytes_whatever_it_is_called() {
    let image = picture(3, 2, |x, y| [x as u8 * 80, y as u8 * 80, 7, 255]);
    let as_png = png::encode(&image);
    assert_eq!(Format::of(&as_png), Some(Format::Png));
    assert_eq!(decode(&as_png), Ok((Format::Png, image.clone())));
    let as_jpeg = jpeg::encode(&image, 90).unwrap();
    assert_eq!(Format::of(&as_jpeg), Some(Format::Jpeg));
    assert!(matches!(decode(&as_jpeg), Ok((Format::Jpeg, read)) if read.width() == 3 && read.height() == 2));
    assert_eq!(Format::of(b"GIF89a"), None);
    assert!(matches!(decode(b"GIF89a"), Err(Error::Invalid(_))));
}

#[test]
fn the_same_size_gives_the_same_picture_and_no_size_gives_none() {
    let image = picture(5, 4, |x, y| [(x * 40) as u8, (y * 60) as u8, 9, (x * y * 10) as u8]);
    assert_eq!(resize(&image, 5, 4).as_ref(), Some(&image));
    assert_eq!(resize(&image, 0, 4), None);
    assert_eq!(resize(&image, 9000, 9000), None);
}

#[test]
fn averaging_is_done_in_linear_light() {
    // Black and white pixels in turn look like half the light, which is 188
    // in sRGB, not the 128 that averaging the numbers would give.
    let checker = picture(16, 16, |x, y| if (x + y) % 2 == 0 { [0, 0, 0, 255] } else { [255, 255, 255, 255] });
    let small = resize(&checker, 1, 1).unwrap();
    assert_eq!(small.pixels(), &[188, 188, 188, 255]);
    let half = resize(&checker, 4, 4).unwrap();
    assert!(half.pixels().chunks_exact(4).all(|p| p[..3].iter().all(|&c| c.abs_diff(188) <= 1) && p[3] == 255));
    // Stripes a pixel wide, made a third as wide: the filter is stretched
    // over every input pixel, so no output pixel lands on a stripe alone.
    let stripes = picture(30, 3, |x, _| if x % 2 == 0 { [0, 0, 0, 255] } else { [255, 255, 255, 255] });
    let third = resize(&stripes, 10, 1).unwrap();
    for p in third.pixels().chunks_exact(4) {
        assert!(p[0].abs_diff(188) <= 12, "{:?}", third.pixels());
    }
}

#[test]
fn the_paeth_predictor_breaks_ties_as_the_standard_says() {
    // PNG section 9.4, written out: the nearest of left, up and corner to
    // left + up - corner, preferring left, then up.
    for a in (0..=255u8).step_by(5) {
        for b in (0..=255u8).step_by(3) {
            for c in (0..=255u8).step_by(7) {
                let p = a as i32 + b as i32 - c as i32;
                let (da, db, dc) = ((p - a as i32).abs(), (p - b as i32).abs(), (p - c as i32).abs());
                let want = if da <= db && da <= dc { a } else if db <= dc { b } else { c };
                assert_eq!(crate::png::paeth(a, b, c), want, "{a} {b} {c}");
            }
        }
    }
    // Up and corner equally near, left further: up.
    assert_eq!(crate::png::paeth(0, 30, 10), 30);
}

#[test]
fn a_flat_picture_stays_flat_at_every_size() {
    for colour in [[10, 200, 30, 255], [255, 255, 255, 255], [0, 0, 0, 255], [90, 60, 30, 128]] {
        let flat = picture(37, 23, |_, _| colour);
        for (w, h) in [(1, 1), (7, 3), (36, 22), (18, 11), (74, 46)] {
            let out = resize(&flat, w, h).unwrap();
            assert!(out.pixels().chunks_exact(4).all(|p| p == colour), "{colour:?} at {w} × {h}");
        }
    }
}

#[test]
fn a_transparent_pixel_gives_no_colour_to_its_neighbours() {
    // Opaque red beside transparent green: green must not show through.
    let image = picture(8, 8, |x, _| if x % 2 == 0 { [255, 0, 0, 255] } else { [0, 255, 0, 0] });
    for (w, h) in [(4, 4), (3, 3), (1, 1)] {
        let out = resize(&image, w, h).unwrap();
        for p in out.pixels().chunks_exact(4) {
            // Alpha is near half, but not exactly: columns in turn are at
            // the very frequency a filter cannot keep or remove cleanly.
            assert_eq!(&p[..3], &[255, 0, 0], "{w} × {h}");
            assert!(p[3] > 64 && p[3] < 192, "{w} × {h}: alpha {}", p[3]);
        }
    }
    // Wholly transparent stays wholly transparent, with no colour.
    let clear = picture(6, 6, |_, _| [40, 50, 60, 0]);
    assert!(resize(&clear, 3, 3).unwrap().pixels().iter().all(|&b| b == 0));
}

#[test]
fn a_gradient_keeps_its_order_and_its_ends() {
    let ramp = picture(256, 4, |x, _| [x as u8, x as u8, x as u8, 255]);
    let out = resize(&ramp, 64, 1).unwrap();
    let values: Vec<u8> = out.pixels().chunks_exact(4).map(|p| p[0]).collect();
    assert!(values.windows(2).all(|w| w[0] <= w[1]), "{values:?}");
    assert!(values[0] <= 3 && values[63] >= 252, "{values:?}");
    // Larger works too, and keeps the ends.
    let big = resize(&ramp, 512, 8).unwrap();
    assert_eq!(big.pixels()[0], 0);
    assert_eq!(big.pixels()[511 * 4], 255);
}

#[test]
fn the_icc_profile_is_kept_and_the_shape_is_kept_by_height_for() {
    let image = picture(40, 30, |_, _| [1, 2, 3, 255]).with_icc(Some(vec![7; 10]));
    assert_eq!(resize(&image, 20, 15).unwrap().icc(), Some(&[7u8; 10][..]));
    assert_eq!(height_for(&image, 20), 15);
    assert_eq!(height_for(&image, 7), 5);
    assert_eq!(height_for(&picture(1000, 1, |_, _| [0; 4]), 10), 1);
    assert_eq!(height_for(&picture(1, 2, |_, _| [0; 4]), 1 << 31), u32::MAX);
}
