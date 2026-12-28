use super::*;

fn list(depth: usize) -> Vec<u8> {
    [vec![0x81; depth], vec![0]].concat()
}

#[test]
fn the_kinds_of_item_are_read() {
    // Values from RFC 8949, appendix A.
    assert_eq!(whole(&[0x17]), Some(Item::Unsigned(23)));
    assert_eq!(whole(&[0x18, 0x18]), Some(Item::Unsigned(24)));
    assert_eq!(whole(&[0x19, 0x03, 0xe8]), Some(Item::Unsigned(1000)));
    assert_eq!(whole(&[0x1a, 0x00, 0x0f, 0x42, 0x40]), Some(Item::Unsigned(1_000_000)));
    assert_eq!(whole(&[0x1b, 0, 0, 0, 0xe8, 0xd4, 0xa5, 0x10, 0x00]), Some(Item::Unsigned(1_000_000_000_000)));
    assert_eq!(whole(&[0x39, 0x03, 0xe7]), Some(Item::Negative(999)));
    assert_eq!(whole(&[0x44, 1, 2, 3, 4]), Some(Item::Bytes(&[1, 2, 3, 4])));
    assert_eq!(whole(&[0x62, 0xc3, 0xbc]), Some(Item::Text("\u{fc}")));
    assert_eq!(whole(&[0x82, 0xf4, 0xf5]), Some(Item::Array(vec![Item::Bool(false), Item::Bool(true)])));
    let map = whole(&[0xa2, 0x01, 0x02, 0x61, b'a', 0x41, 9]).unwrap();
    assert_eq!(map.get(&Item::Unsigned(1)), Some(&Item::Unsigned(2)));
    assert_eq!(map.text_key("a").and_then(Item::as_bytes), Some(&[9][..]));
    assert_eq!(map.text_key("b"), None);
}

#[test]
fn a_float_null_or_undefined_is_read_past() {
    for bytes in [&[0xf6][..], &[0xf7], &[0xf9, 0x3c, 0x00], &[0xfa, 1, 2, 3, 4], &[0xfb, 1, 2, 3, 4, 5, 6, 7, 8]] {
        assert_eq!(whole(bytes), Some(Item::Other), "{bytes:x?}");
    }
}

#[test]
fn the_first_item_tells_where_it_ends() {
    assert_eq!(first(&[0x41, 7, 0x01, 0x02]), Some((Item::Bytes(&[7]), 2)));
    assert_eq!(whole(&[0x41, 7, 0x01]), None);
}

#[test]
fn a_number_or_length_that_is_not_in_its_shortest_form_is_refused() {
    for bytes in [&[0x18, 0x17][..], &[0x19, 0, 0xff], &[0x1a, 0, 0, 0xff, 0xff], &[0x1b, 0, 0, 0, 0, 0xff, 0xff, 0xff, 0xff], &[0x58, 0x01, 7]] {
        assert_eq!(whole(bytes), None, "{bytes:x?}");
    }
}

#[test]
fn indefinite_lengths_tags_and_reserved_heads_are_refused() {
    for bytes in [&[0x5f, 0x41, 1, 0xff][..], &[0x9f, 0xff], &[0xbf, 0xff], &[0xc0, 0x00], &[0x1c], &[0xf8, 0x20], &[0xff]] {
        assert_eq!(whole(bytes), None, "{bytes:x?}");
    }
}

#[test]
fn a_repeated_key_is_refused() {
    assert!(whole(&[0xa2, 0x01, 0x00, 0x02, 0x00]).is_some());
    assert_eq!(whole(&[0xa2, 0x01, 0x00, 0x01, 0x05]), None);
    assert_eq!(whole(&[0xa1, 0xf6, 0x00]), None, "a key that was not kept");
}

#[test]
fn deep_nesting_is_refused() {
    assert!(whole(&list(MAX_DEPTH)).is_some());
    assert_eq!(whole(&list(MAX_DEPTH + 1)), None);
    assert_eq!(whole(&list(1_000_000)), None);
}

#[test]
fn bytes_that_end_early_are_refused() {
    let whole_map = [0xa1, 0x63, b'k', b'e', b'y', 0x82, 0x19, 0x03, 0xe8, 0x42, 1, 2];
    assert!(whole(&whole_map).is_some());
    for end in 0..whole_map.len() {
        assert_eq!(first(&whole_map[..end]), None, "{end}");
    }
    // Lengths far past the end.
    assert_eq!(whole(&[0x5b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]), None);
    assert_eq!(whole(&[0x9b, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]), None);
    assert_eq!(whole(&[0x61, 0xff]), None, "not UTF-8");
}

#[test]
fn a_collection_of_more_than_64_items_is_refused() {
    let mut map = vec![0xb8, 65];
    for i in 0..65u8 {
        map.extend_from_slice(&[0x18, i + 24, 0]);
    }
    assert_eq!(whole(&map), None);
    let mut array = vec![0x98, 65];
    array.extend(std::iter::repeat_n(0u8, 65));
    assert_eq!(whole(&array), None);
    let mut array = vec![0x98, 64];
    array.extend(std::iter::repeat_n(0u8, 64));
    assert!(whole(&array).is_some());
}
