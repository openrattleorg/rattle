// Copyright 2027 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use crate::{message, valid_numbers, Error, ErrorKind, Limits};

message! {
    #[derive(Debug, PartialEq)]
    struct Scalars {
        1 => double: f64 as double,
        2 => float: f32 as float,
        3 => signed: i32 as int32,
        4 => long: i64 as int64,
        5 => unsigned: u32 as uint32,
        6 => wide: u64 as uint64,
        7 => zigzag: i32 as sint32,
        8 => long_zigzag: i64 as sint64,
        9 => fixed: u32 as fixed32,
        10 => wide_fixed: u64 as fixed64,
        11 => signed_fixed: i32 as sfixed32,
        12 => long_signed_fixed: i64 as sfixed64,
        13 => flag: bool as bool,
        14 => text: String as string,
        15 => bytes: Vec<u8> as bytes,
        16 => state: i32 as enumeration,
    }
}

message! {
    #[derive(Debug, PartialEq)]
    struct Part {
        1 => x: u32 as uint32,
        2 => y: u32 as uint32,
        3 => more: Vec<u32> as repeated uint32,
    }
}

message! {
    #[derive(Debug, PartialEq)]
    struct Order {
        8 => state: i32 as enumeration,
        3 => sizes: Vec<u32> as repeated uint32,
        1 => name: String as string,
        4 => place: Option<Part> as message,
        5 => parts: Vec<Part> as repeated message,
        6 => stock: BTreeMap<String, i64> as map(string, int64),
        7 => note: Option<String> as optional string,
        11 => labels: Vec<String> as repeated string,
        12 => samples: Vec<u32> as repeated fixed32,
        13 => data: Vec<Vec<u8>> as repeated bytes,
        14 => bins: BTreeMap<u32, Part> as map(uint32, message),
        #[derive(Debug, PartialEq)]
        oneof paid: Option<Paid> {
            2 => Cash(u64) as uint64,
            9 => Card(String) as string,
            10 => Voucher(Part) as message,
        },
        #[derive(Debug, PartialEq)]
        oneof delivery: Option<Delivery> {
            15 => Mail(bool) as bool,
        },
    }
}

message! {
    #[derive(Debug, PartialEq)]
    struct FieldBounds {
        1 => first: u32 as uint32,
        536870911 => last: u32 as uint32,
    }
}

message! {
    #[derive(Debug, PartialEq)]
    struct Empty {}
}

message! {
    struct Tree {
        1 => child: Option<Box<Tree>> as message,
        2 => value: u32 as uint32,
    }
}

fn scalar_bytes(value: Scalars, bytes: &[u8]) {
    assert_eq!(value.encode().as_slice(), bytes);
    assert_eq!(Scalars::decode(bytes).unwrap(), value);
}

#[test]
fn signed_varints_use_sign_extension_and_keep_unknown_enums() {
    scalar_bytes(Scalars { signed: i32::MIN, long: i64::MIN, state: -1, ..Scalars::default() },
        &[
            0x18, 0x80, 0x80, 0x80, 0x80, 0xf8, 0xff, 0xff, 0xff, 0xff, 0x01,
            0x20, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01,
            0x80, 0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
        ]);
    scalar_bytes(Scalars { signed: i32::MAX, long: i64::MAX, state: i32::MAX, ..Scalars::default() },
        &[
            0x18, 0xff, 0xff, 0xff, 0xff, 0x07,
            0x20, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
            0x80, 0x01, 0xff, 0xff, 0xff, 0xff, 0x07,
        ]);
    scalar_bytes(Scalars { state: i32::MIN, ..Scalars::default() },
        &[0x80, 0x01, 0x80, 0x80, 0x80, 0x80, 0xf8, 0xff, 0xff, 0xff, 0xff, 0x01]);
}

#[test]
fn unsigned_varints_cover_both_word_sizes() {
    scalar_bytes(Scalars { unsigned: u32::MAX, wide: u64::MAX, ..Scalars::default() },
        &[
            0x28, 0xff, 0xff, 0xff, 0xff, 0x0f,
            0x30, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
        ]);
}

#[test]
fn zigzag_uses_both_word_sizes_and_both_signs() {
    scalar_bytes(Scalars { zigzag: -1, long_zigzag: 1, ..Scalars::default() },
        &[0x38, 0x01, 0x40, 0x02]);
    scalar_bytes(Scalars { zigzag: i32::MIN, long_zigzag: i64::MIN, ..Scalars::default() },
        &[
            0x38, 0xff, 0xff, 0xff, 0xff, 0x0f,
            0x40, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
        ]);
    scalar_bytes(Scalars { zigzag: i32::MAX, long_zigzag: i64::MAX, ..Scalars::default() },
        &[
            0x38, 0xfe, 0xff, 0xff, 0xff, 0x0f,
            0x40, 0xfe, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
        ]);
}

#[test]
fn narrow_varints_use_only_the_low_word() {
    let value = Scalars::decode(&[
        0x18, 0x81, 0x80, 0x80, 0x80, 0x10,
        0x28, 0x81, 0x80, 0x80, 0x80, 0x10,
        0x38, 0x81, 0x80, 0x80, 0x80, 0x10,
        0x80, 0x01, 0xff, 0xff, 0xff, 0xff, 0x1f,
    ]).unwrap();
    assert_eq!((value.signed, value.unsigned, value.zigzag, value.state), (1, 1, -1, -1));
}

#[test]
fn fixed_width_scalars_are_little_endian() {
    scalar_bytes(Scalars {
        fixed: u32::MAX, wide_fixed: u64::MAX, signed_fixed: i32::MIN,
        long_signed_fixed: i64::MIN, ..Scalars::default()
    }, &[
        0x4d, 0xff, 0xff, 0xff, 0xff,
        0x51, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0x5d, 0x00, 0x00, 0x00, 0x80,
        0x61, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80,
    ]);
    scalar_bytes(Scalars {
        fixed: 0x04030201, wide_fixed: 0x0807060504030201, signed_fixed: i32::MAX,
        long_signed_fixed: i64::MAX, ..Scalars::default()
    }, &[
        0x4d, 1, 2, 3, 4,
        0x51, 1, 2, 3, 4, 5, 6, 7, 8,
        0x5d, 0xff, 0xff, 0xff, 0x7f,
        0x61, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
    ]);
}

#[test]
fn float_and_double_keep_the_wire_bits() {
    scalar_bytes(Scalars { double: f64::MAX, float: f32::MAX, ..Scalars::default() },
        &[0x09, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xef, 0x7f, 0x15, 0xff, 0xff, 0x7f, 0x7f]);
    scalar_bytes(Scalars { double: f64::MIN, float: f32::MIN, ..Scalars::default() },
        &[0x09, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xef, 0xff, 0x15, 0xff, 0xff, 0x7f, 0xff]);
    let bytes = [
        0x09, 0x34, 0x12, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, // NaN payload
        0x15, 0x00, 0x00, 0x80, 0xff, // negative infinity
    ];
    let got = Scalars::decode(&bytes).unwrap();
    assert_eq!(got.double.to_bits(), 0x7ff8000000001234);
    assert_eq!(got.float.to_bits(), 0xff800000);
    assert_eq!(got.encode().as_slice(), &bytes);
}

#[test]
fn text_is_utf8_and_bytes_are_opaque() {
    scalar_bytes(Scalars {
        flag: true, text: "é🐈".to_string(), bytes: vec![0, 0x80, 0xff], ..Scalars::default()
    }, &[0x68, 1, 0x72, 6, 0xc3, 0xa9, 0xf0, 0x9f, 0x90, 0x88, 0x7a, 3, 0, 0x80, 0xff]);
}

#[test]
fn every_nonzero_varint_is_true() {
    assert!(Scalars::decode(&[0x68, 2]).unwrap().flag);
    assert!(Scalars::decode(&[0x68, 0x80, 0x80, 0x80, 0x80, 0x10]).unwrap().flag);
    assert!(!Scalars::decode(&[0x68, 0x80, 0]).unwrap().flag);
}

#[test]
fn unset_fields_and_implicit_defaults_are_omitted() {
    assert!(Scalars::default().encode().is_empty());
    assert!(Order::default().encode().is_empty());
    assert_eq!(Empty::decode(&[]).unwrap().encode(), Vec::<u8>::new());
    let value = Scalars::decode(&[0x18, 0, 0x68, 0, 0x72, 0, 0x7a, 0]).unwrap();
    assert_eq!(value, Scalars::default());
}

#[test]
fn negative_zero_is_written_for_both_float_widths() {
    let bytes = [0x09, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x15, 0, 0, 0, 0x80];
    let value = Scalars { double: -0.0, float: -0.0, ..Scalars::default() };
    assert_eq!(value.encode().as_slice(), &bytes);
    let decoded = Scalars::decode(&bytes).unwrap();
    assert_eq!(decoded.double.to_bits(), 0x8000000000000000);
    assert_eq!(decoded.float.to_bits(), 0x80000000);
}

#[test]
fn fields_and_oneof_cases_are_written_in_number_order() {
    let value = Order {
        state: 12, name: "x".to_string(), paid: Some(Paid::Cash(9)),
        delivery: Some(Delivery::Mail(true)), ..Order::default()
    };
    assert_eq!(value.encode(), vec![0x0a, 1, b'x', 0x10, 9, 0x40, 12, 0x78, 1]);
}

#[test]
fn explicit_presence_writes_defaults_and_empty_messages() {
    let value = Order {
        note: Some(String::new()), place: Some(Part::default()), paid: Some(Paid::Cash(0)),
        delivery: Some(Delivery::Mail(false)), parts: vec![Part::default()], ..Order::default()
    };
    let bytes = [0x10, 0, 0x22, 0, 0x2a, 0, 0x3a, 0, 0x78, 0];
    assert_eq!(value.encode().as_slice(), &bytes);
    assert_eq!(Order::decode(&bytes).unwrap(), value);
}

#[test]
fn repeated_numbers_mix_packed_and_single_values_in_input_order() {
    let mixed = [
        0x18, 1, 0x1a, 3, 0, 0xac, 0x02, 0x1a, 0, 0x18, 2, 0x1a, 1, 3,
        0x65, 4, 3, 2, 1, 0x62, 4, 8, 7, 6, 5,
    ];
    let order = Order::decode(&mixed).unwrap();
    assert_eq!(order.sizes, vec![1, 0, 300, 2, 3]);
    assert_eq!(order.samples, vec![0x01020304, 0x05060708]);
    assert_eq!(order.encode(), vec![
        0x1a, 6, 1, 0, 0xac, 0x02, 2, 3, 0x62, 8, 4, 3, 2, 1, 8, 7, 6, 5,
    ]);
}

#[test]
fn empty_packed_segments_add_nothing() {
    let order = Order::decode(&[0x1a, 0, 0x62, 0]).unwrap();
    assert!(order.sizes.is_empty());
    assert!(order.samples.is_empty());
    assert!(order.encode().is_empty());
}

#[test]
fn repeated_strings_bytes_and_messages_have_individual_lengths() {
    let bytes = [
        0x2a, 2, 0x08, 6, 0x2a, 2, 0x10, 7,
        0x5a, 1, b'x', 0x5a, 0,
        0x6a, 2, 0xff, 0, 0x6a, 0,
    ];
    let order = Order::decode(&bytes).unwrap();
    assert_eq!(order.parts, vec![Part { x: 6, ..Part::default() }, Part { y: 7, ..Part::default() }]);
    assert_eq!(order.labels, vec!["x".to_string(), String::new()]);
    assert_eq!(order.data, vec![vec![0xff, 0], vec![]]);
    assert_eq!(order.encode().as_slice(), &bytes);
}

#[test]
fn the_last_single_scalar_and_optional_value_wins() {
    let bytes = [0x0a, 1, b'a', 0x40, 1, 0x3a, 1, b'x', 0x0a, 0, 0x40, 2, 0x3a, 0];
    let order = Order::decode(&bytes).unwrap();
    assert!(order.name.is_empty());
    assert_eq!(order.state, 2);
    assert_eq!(order.note, Some(String::new()));
}

#[test]
fn a_single_message_merges_recursively_in_wire_order() {
    let bytes = [
        0x22, 4, 0x08, 7, 0x18, 4,
        0x22, 6, 0x08, 0, 0x10, 2, 0x18, 5,
        0x22, 0,
    ];
    let order = Order::decode(&bytes).unwrap();
    assert_eq!(order.place, Some(Part { x: 0, y: 2, more: vec![4, 5] }));
    let tree = Tree::decode(&[0x0a, 4, 0x0a, 2, 0x10, 8, 0x0a, 2, 0x10, 9]).unwrap();
    let child = tree.child.unwrap();
    assert_eq!(child.value, 9);
    assert_eq!(child.child.unwrap().value, 8);
}

#[test]
fn the_same_oneof_message_merges_and_a_switched_case_starts_fresh() {
    let fragments = [0x52, 2, 0x08, 7, 0x52, 2, 0x10, 8];
    let order = Order::decode(&fragments).unwrap();
    assert_eq!(order.paid, Some(Paid::Voucher(Part { x: 7, y: 8, ..Part::default() })));
    let order = Order::decode(&[0x52, 2, 0x08, 7, 0x4a, 0, 0x52, 2, 0x10, 8]).unwrap();
    assert_eq!(order.paid, Some(Paid::Voucher(Part { y: 8, ..Part::default() })));
}

#[test]
fn the_last_oneof_scalar_case_and_value_wins() {
    let bytes = [0x10, 7, 0x4a, 1, b'x', 0x10, 8, 0x10, 0];
    let order = Order::decode(&bytes[..5]).unwrap();
    assert_eq!(order.paid, Some(Paid::Card("x".to_string())));
    let order = Order::decode(&bytes).unwrap();
    assert_eq!(order.paid, Some(Paid::Cash(0)));
}

#[test]
fn map_entries_have_default_keys_and_values_and_the_last_entry_wins() {
    let bytes = [
        0x32, 2, 0x10, 7,              // missing key
        0x32, 5, 0x0a, 1, b'a', 0x10, 8,
        0x32, 3, 0x0a, 1, b'a',        // missing value replaces 8
        0x32, 0,                      // missing both replaces the entry for ""
        0x32, 3, 0x0a, 1, b'b',
        0x32, 2, 0x10, 9,
    ];
    let order = Order::decode(&bytes).unwrap();
    assert_eq!(order.stock, BTreeMap::from([
        (String::new(), 9), ("a".to_string(), 0), ("b".to_string(), 0),
    ]));
    assert_eq!(order.encode(), vec![
        0x32, 2, 0x10, 9, 0x32, 3, 0x0a, 1, b'a', 0x32, 3, 0x0a, 1, b'b',
    ]);
    assert_eq!(Order::decode(&[0x32, 0]).unwrap().stock.get(""), Some(&0));
}

#[test]
fn message_values_merge_within_a_map_entry_and_replace_across_entries() {
    let bytes = [
        0x72, 10, 0x08, 1, 0x12, 2, 0x08, 7, 0x12, 2, 0x10, 8,
        0x72, 6, 0x08, 2, 0x12, 2, 0x08, 9,
        0x72, 2, 0x08, 2,
    ];
    let order = Order::decode(&bytes).unwrap();
    assert_eq!(order.bins.get(&1), Some(&Part { x: 7, y: 8, ..Part::default() }));
    assert_eq!(order.bins.get(&2), Some(&Part::default()));
    assert_eq!(order.encode(), vec![
        0x72, 8, 0x08, 1, 0x12, 4, 0x08, 7, 0x10, 8, 0x72, 4, 0x08, 2, 0x12, 0,
    ]);
}

#[test]
fn unknown_fields_and_nested_groups_are_skipped() {
    let bytes = [
        0x80, 0x01, 0x81, 0, // unknown varint
        0x89, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, // unknown fixed64
        0x92, 0x01, 2, 0xff, 0, // unknown length-delimited
        0x9b, 0x01, 0x0a, 1, b'x', // group 19 containing a known-numbered tag
        0xa3, 0x01, 0x08, 1, 0xa4, 0x01, // group 20 inside it
        0x9c, 0x01, // closes only group 19
        0xad, 0x01, 0, 0, 0, 0, // unknown fixed32
        0x40, 3, // known enum
    ];
    let order = Order::decode(&bytes).unwrap();
    assert!(order.name.is_empty());
    assert_eq!(order.state, 3);
    assert_eq!(order.encode(), vec![0x40, 3]);
}

#[test]
fn known_numbers_with_other_wire_types_are_skipped() {
    let bytes = [
        0x0d, 1, 2, 3, 4, // string as fixed32
        0x1d, 0, 0, 0, 0, // repeated varints as fixed32
        0x3a, 1, b'a', 0x38, 9, // optional string then varint
        0x20, 0, // message as varint
        0x30, 0, // map as varint
        0x10, 7, 0x48, 9, // cash then card as varint
        0x43, 0x44, // a group with the number of the enum
        0x32, 4, 0x08, 1, 0x12, 0, // wrong wire types for the key and value
        0x40, 12,
    ];
    let order = Order::decode(&bytes).unwrap();
    assert!(order.name.is_empty());
    assert!(order.sizes.is_empty());
    assert!(order.place.is_none());
    assert_eq!(order.note, Some("a".to_string()));
    assert_eq!(order.paid, Some(Paid::Cash(7)));
    assert_eq!(order.stock, BTreeMap::from([(String::new(), 0)]));
    assert_eq!(order.state, 12);
}

#[test]
fn the_first_and_last_field_numbers_are_valid_on_the_wire() {
    let bytes = [0x08, 1, 0xf8, 0xff, 0xff, 0xff, 0x0f, 2];
    let value = FieldBounds { first: 1, last: 2 };
    assert_eq!(value.encode().as_slice(), &bytes);
    assert_eq!(FieldBounds::decode(&bytes).unwrap(), value);
}

#[test]
fn schema_numbers_must_be_unique_and_in_range() {
    assert!(valid_numbers(&[]));
    assert!(valid_numbers(&[536870911, 1, 5]));
    assert!(!valid_numbers(&[0]));
    assert!(!valid_numbers(&[536870912]));
    assert!(!valid_numbers(&[1, 2, 1]));
    assert!(valid_numbers(&[18_999, 20_000]));
    assert!(!valid_numbers(&[19_000]));
    assert!(!valid_numbers(&[1, 19_999]));
}

/// Messages in a module that gives the macro's own words another meaning.
mod borrowed_names {
    use std::io::Result;

    crate::message! {
        pub struct Coding {
            1 => x: u32 as uint32,
        }
    }

    crate::message! {
        pub struct Holder {
            2 => tail: Option<Coding> as message,
            oneof item: Option<Item> {
                1 => One(Coding) as message,
            },
        }
    }

    pub fn first(bytes: &[u8]) -> Result<u32> {
        match Holder::decode(bytes) {
            Ok(Holder { item: Some(Item::One(part)), .. }) => Ok(part.x),
            _ => Err(std::io::ErrorKind::InvalidData.into()),
        }
    }
}

#[test]
fn a_module_may_use_the_names_result_and_coding_for_itself() {
    assert_eq!(borrowed_names::first(&[0x0a, 2, 0x08, 7]).unwrap(), 7);
    assert!(borrowed_names::first(&[0x0a, 2, 0x08]).is_err());
}

fn refused(bytes: &[u8], kind: ErrorKind, offset: usize) {
    assert_eq!(Order::decode(bytes).unwrap_err(), Error { offset, kind });
}

fn limited(bytes: &[u8], depth: usize, elements: usize) -> Result<Order, Error> {
    Order::decode_with(bytes, &Limits { depth, elements })
}

#[test]
fn an_error_says_where_and_why() {
    let error = Order::decode(&[0x0a, 2, b'a', 0xff]).unwrap_err();
    assert_eq!(error.to_string(), "byte 3: a string isn't UTF-8");
}

#[test]
fn cut_input_reports_the_first_missing_byte() {
    refused(&[0x80], ErrorKind::Truncated, 1);
    refused(&[0x10, 0x80], ErrorKind::Truncated, 2);
    refused(&[0x65, 0, 0], ErrorKind::Truncated, 3);
    refused(&[0x22, 1, 0x08, 0x40, 1], ErrorKind::Truncated, 3);
    refused(&[0x83, 0x01], ErrorKind::Truncated, 2); // an open group at EOF
}

#[test]
fn varints_that_do_not_fit_are_refused_at_the_tenth_byte() {
    let mut data = [0x10, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 2, 0];
    refused(&data[..11], ErrorKind::VarintOverflow, 10);
    data[10] = 0x80;
    refused(&data, ErrorKind::VarintOverflow, 10);
    let packed = [0x1a, 10, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 2];
    refused(&packed, ErrorKind::VarintOverflow, 11);
}

#[test]
fn field_zero_and_fields_above_the_maximum_are_refused_at_the_tag() {
    refused(&[0x40, 0, 0, 0], ErrorKind::FieldNumber, 2);
    refused(&[0x80, 0x80, 0x80, 0x80, 0x10, 0], ErrorKind::FieldNumber, 0);
    refused(&[0x88, 0x80, 0x80, 0x80, 0x10, 0], ErrorKind::FieldNumber, 0);
}

#[test]
fn wire_types_six_and_seven_are_refused_at_the_tag() {
    refused(&[0x40, 0, 0x0e], ErrorKind::WireType, 2);
    refused(&[0x40, 0, 0x8f, 0x01], ErrorKind::WireType, 2);
}

#[test]
fn a_group_end_needs_an_open_group_with_the_same_number() {
    refused(&[0x0c], ErrorKind::UnexpectedEndGroup, 0);
    refused(&[0x83, 0x01, 0x8c, 0x01], ErrorKind::WrongEndGroup, 2);
    refused(&[0x83, 0x01, 0x8b, 0x01, 0x84, 0x01, 0x8c, 0x01], ErrorKind::WrongEndGroup, 4);
    assert!(Order::decode(&[0x83, 0x01, 0x83, 0x01, 0x84, 0x01, 0x84, 0x01]).is_ok());
}

#[test]
fn announced_lengths_must_fit_before_a_payload_is_used() {
    refused(&[0x40, 1, 0x0a, 2, b'a'], ErrorKind::LengthPastEnd, 3);
    refused(&[0x22, 3, 0x1a, 2, 1, 0x40, 1], ErrorKind::LengthPastEnd, 3);
    refused(&[
        0x0a, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x01,
    ], ErrorKind::LengthPastEnd, 1);
}

#[test]
fn invalid_text_reports_the_first_unreadable_character_at_its_absolute_offset() {
    refused(&[0x0a, 2, b'a', 0xc3], ErrorKind::Utf8, 3);
    refused(&[0x32, 4, 0x0a, 2, b'a', 0xff], ErrorKind::Utf8, 5);
}

#[test]
fn a_packed_number_cannot_continue_into_the_next_field() {
    refused(&[0x1a, 2, 1, 0x80, 0x40, 1], ErrorKind::TruncatedPacked, 4);
    refused(&[0x62, 5, 0, 0, 0, 0, 1, 0x40, 1], ErrorKind::TruncatedPacked, 7);
}

#[test]
fn depth_counts_messages_map_entries_and_groups_but_not_packing() {
    assert_eq!(Limits::default(), Limits { depth: 100, elements: 1_000_000 });
    assert!(limited(&[0x1a, 1, 1], 0, 1).is_ok());
    assert!(limited(&[0x22, 0], 1, 1).is_ok());
    assert_eq!(limited(&[0x22, 0], 0, 1).unwrap_err(), Error { offset: 0, kind: ErrorKind::DepthLimit });
    assert_eq!(limited(&[0x32, 0], 0, 1).unwrap_err(), Error { offset: 0, kind: ErrorKind::DepthLimit });
    assert_eq!(limited(&[0x72, 2, 0x12, 0], 1, 2).unwrap_err(), Error { offset: 2, kind: ErrorKind::DepthLimit });
    let group = [0x22, 4, 0x83, 0x01, 0x84, 0x01];
    assert!(limited(&group, 2, 1).is_ok());
    assert_eq!(limited(&group, 1, 1).unwrap_err(), Error { offset: 2, kind: ErrorKind::DepthLimit });
    let groups = [0x83, 0x01, 0x8b, 0x01, 0x8c, 0x01, 0x84, 0x01];
    assert!(limited(&groups, 2, 0).is_ok());
    assert_eq!(limited(&groups, 1, 0).unwrap_err(), Error { offset: 2, kind: ErrorKind::DepthLimit });
}

#[test]
fn the_default_depth_refuses_the_next_group_after_one_hundred() {
    let mut groups = vec![0x0b; 100];
    groups.extend_from_slice(&[0x0c; 100]);
    assert!(Order::decode(&groups).is_ok());
    groups.insert(100, 0x0b);
    groups.push(0x0c);
    refused(&groups, ErrorKind::DepthLimit, 100);
}

#[test]
fn the_element_budget_is_shared_and_counts_each_packed_and_nested_item() {
    let bytes = [
        0x1a, 2, 1, 2,              // elements 1 and 2
        0x22, 2, 0x08, 1,          // elements 3 and 4
        0x2a, 0, 0x2a, 0,          // elements 5 and 6
        0x32, 2, 0x10, 1,          // elements 7 and 8
        0x40, 1, 0x40, 2,          // elements 9 and 10, even when overwritten
        0x80, 0x01, 1,             // unknown
    ];
    for (limit, offset) in [2, 3, 4, 6, 8, 10, 12, 14, 16, 18].iter().enumerate() {
        assert_eq!(limited(&bytes, 10, limit).unwrap_err(), Error {
            offset: *offset, kind: ErrorKind::ElementLimit,
        });
    }
    assert!(limited(&bytes, 10, 10).is_ok());
    assert!(limited(&[0x1a, 0, 0x83, 0x01, 0x84, 0x01], 1, 0).is_ok());
    assert_eq!(limited(&[0x2a, 0, 0x2a, 0], 1, 1).unwrap_err(), Error {
        offset: 2, kind: ErrorKind::ElementLimit,
    });
    assert_eq!(limited(&[0x3a, 0, 0x10, 0], 0, 1).unwrap_err(), Error {
        offset: 2, kind: ErrorKind::ElementLimit,
    });
}

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        let mut bits = self.0;
        bits ^= bits << 13;
        bits ^= bits >> 7;
        bits ^= bits << 17;
        self.0 = bits;
        bits
    }

    fn text(&mut self) -> String {
        let alphabet = ['a', 'z', 'é', '🐈', '\0'];
        let count = self.next() % 6;
        let mut text = String::new();
        for _ in 0..count {
            text.push(alphabet[(self.next() % 5) as usize]);
        }
        text
    }

    fn part(&mut self) -> Part {
        Part {
            x: self.next() as u32,
            y: self.next() as u32,
            more: vec![self.next() as u32, 0, self.next() as u32],
        }
    }

    fn order(&mut self) -> Order {
        let mut order = Order::default();
        order.name = self.text();
        order.state = self.next() as i32;
        order.paid = match self.next() % 4 {
            0 => None,
            1 => Some(Paid::Cash(self.next())),
            2 => Some(Paid::Card(self.text())),
            _ => Some(Paid::Voucher(self.part())),
        };
        if self.next() % 2 == 0 {
            order.note = Some(self.text());
            order.place = Some(self.part());
        }
        for _ in 0..self.next() % 5 {
            order.sizes.push(self.next() as u32);
            order.samples.push(self.next() as u32);
            order.labels.push(self.text());
            order.data.push(self.next().to_le_bytes().to_vec());
            order.parts.push(self.part());
            order.stock.insert(self.text(), self.next() as i64);
            order.bins.insert(self.next() as u32, self.part());
        }
        order
    }
}

#[test]
fn fixed_seed_messages_round_trip() {
    for seed in [1u64, 0x123456789abcdef0, 0xfedcba9876543210, u64::MAX] {
        let mut random = Random(seed);
        for _ in 0..64 {
            let order = random.order();
            let bytes = order.encode();
            assert_eq!(Order::decode(&bytes).unwrap(), order);
        }
    }
}

#[test]
fn every_prefix_is_decoded_or_refused_without_panicking() {
    let mut random = Random(0x9911);
    for _ in 0..16 {
        let bytes = random.order().encode();
        for end in 0..=bytes.len() {
            let _ = Order::decode(&bytes[..end]);
        }
    }
    let bytes = [0x83, 0x01, 0x8b, 0x01, 0x08, 0xac, 0x02, 0x8c, 0x01, 0x84, 0x01];
    assert!(Order::decode(&bytes).is_ok());
    for end in 0..=bytes.len() {
        let _ = Order::decode(&bytes[..end]);
    }
}
