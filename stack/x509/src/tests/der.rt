use crate::der::{self, tag, Reader};
use crate::error::Error;
use super::*;

#[test]
fn a_short_and_a_long_length_are_read() {
    assert_eq!(read_one(&[0x04, 0x02, 0xAA, 0xBB]).unwrap().content, &[0xAA, 0xBB]);
    let body = vec![7u8; 200];
    let el = tlv(0x04, &body);
    assert_eq!(&el[..3], &[0x04, 0x81, 200]);
    assert_eq!(read_one(&el).unwrap().content.len(), 200);
    let body = vec![7u8; 300];
    let el = tlv(0x04, &body);
    assert_eq!(&el[..4], &[0x04, 0x82, 0x01, 0x2C]);
    assert_eq!(read_one(&el).unwrap().content.len(), 300);
    // 127 is the largest short length and 128 the smallest long one.
    assert_eq!(read_one(&tlv(0x04, &[0; 127])).unwrap().content.len(), 127);
    assert_eq!(read_one(&tlv(0x04, &[0; 128])).unwrap().content.len(), 128);
}

#[test]
fn a_length_that_is_not_the_shortest_is_refused() {
    // Bad length even when the content is missing.
    assert_eq!(read_one(&[0x04, 0x81, 1]).unwrap_err(), Error::BadLength);
    // 5 in the long form.
    assert_eq!(read_one(&[0x04, 0x81, 0x05, 1, 2, 3, 4, 5]).unwrap_err(), Error::BadLength);
    // 127 in the long form (below 128).
    let mut v = vec![0x04, 0x81, 127];
    v.extend(vec![0u8; 127]);
    assert_eq!(read_one(&v).unwrap_err(), Error::BadLength);
    // 128 with a leading zero byte.
    let mut v = vec![0x04, 0x82, 0x00, 0x80];
    v.extend(vec![0u8; 128]);
    assert_eq!(read_one(&v).unwrap_err(), Error::BadLength);
}

#[test]
fn the_indefinite_length_and_big_length_fields_are_refused() {
    assert_eq!(read_one(&[0x30, 0x80, 0x00, 0x00]).unwrap_err(), Error::IndefiniteLength);
    assert_eq!(read_one(&[0x30, 0x85]).unwrap_err(), Error::BadLength);
    assert_eq!(read_one(&[0x30, 0x85, 1, 0, 0, 0, 0]).unwrap_err(), Error::BadLength);
    assert_eq!(read_one(&[0x30, 0xFF, 1]).unwrap_err(), Error::BadLength);
}

#[test]
fn a_tag_with_a_high_number_is_refused() {
    assert_eq!(read_one(&[0x1F, 0x20, 0x00]).unwrap_err(), Error::HighTagNumber);
    assert_eq!(read_one(&[0xBF, 0x81, 0x00, 0x00]).unwrap_err(), Error::HighTagNumber);
    // Tag number 30 is the largest that fits the one-byte form.
    assert!(read_one(&[0x1E, 0x00]).is_ok());
}

#[test]
fn a_length_past_the_end_or_a_cut_header_is_truncated() {
    assert_eq!(read_one(&[]).unwrap_err(), Error::Truncated);
    assert_eq!(read_one(&[0x04]).unwrap_err(), Error::Truncated);
    assert_eq!(read_one(&[0x04, 0x03, 1, 2]).unwrap_err(), Error::Truncated);
    assert_eq!(read_one(&[0x04, 0x82, 0x00]).unwrap_err(), Error::Truncated);
    assert_eq!(read_one(&[0x04, 0x82, 0x01]).unwrap_err(), Error::Truncated);
    // A length near the top of its field cannot overflow a position.
    assert_eq!(read_one(&[0x04, 0x84, 0xFF, 0xFF, 0xFF, 0xFF, 1]).unwrap_err(), Error::Truncated);
}

#[test]
fn a_read_borrows_just_one_element_and_an_error_consumes_nothing() {
    let data = [5, 0, 4, 1, 42, 0x1f];
    let mut r = Reader::new(&data);
    assert_eq!(r.read().unwrap().raw, &data[..2]);
    let x = r.read().unwrap();
    assert_eq!(x.raw.as_ptr_range(), data[2..5].as_ptr_range());
    assert_eq!(x.content.as_ptr_range(), data[4..5].as_ptr_range());
    assert_eq!(r.read(), Err(Error::HighTagNumber));
    assert_eq!(r.peek_tag(), Some(0x1f));
}

#[test]
fn the_reader_finishes_expects_and_peeks() {
    let data = [0x02, 0x01, 0x05, 0x04, 0x00];
    let mut r = Reader::new(&data);
    assert_eq!(r.peek_tag(), Some(0x02));
    assert_eq!(r.expect(tag::OCTET_STRING).unwrap_err(), Error::UnexpectedTag);
    // A failed `expect` leaves the element in place.
    assert_eq!(r.expect(tag::INTEGER).unwrap().content, &[5]);
    assert_eq!(r.optional(tag::INTEGER).unwrap(), None);
    assert_eq!(r.finish().unwrap_err(), Error::TrailingData);
    assert!(r.optional(tag::OCTET_STRING).unwrap().is_some());
    assert!(r.finish().is_ok());
    assert_eq!(r.optional(tag::OCTET_STRING).unwrap(), None);
    assert_eq!(r.peek_tag(), None);
}

#[test]
fn integers_have_no_needless_leading_byte() {
    assert!(der::integer(&[0x00]).is_ok());
    assert!(der::integer(&[0x7F]).is_ok());
    assert!(der::integer(&[0x00, 0x80]).is_ok());
    assert!(der::integer(&[0xFF, 0x7F]).is_ok());
    assert_eq!(der::integer(&[]).unwrap_err(), Error::BadInteger);
    assert_eq!(der::integer(&[0x00, 0x7F]).unwrap_err(), Error::BadInteger);
    assert_eq!(der::integer(&[0xFF, 0x80]).unwrap_err(), Error::BadInteger);
    assert_eq!(der::integer(&[0xFF, 0xC3]).unwrap_err(), Error::BadInteger);
    assert_eq!(der::positive_integer(&[0x00, 0x80]).unwrap(), &[0x80]);
    assert_eq!(der::positive_integer(&[0x01, 0x00]).unwrap(), &[0x01, 0x00]);
    assert_eq!(der::positive_integer(&[0x00]).unwrap_err(), Error::BadInteger);
    assert_eq!(der::non_negative_integer(&[0x00]).unwrap(), &[0x00]);
    assert_eq!(der::non_negative_integer(&[0x00, 0x80]).unwrap(), &[0x80]);
    assert_eq!(der::small_integer(&[0x00, 0xFF, 0xFF, 0xFF, 0xFF]).unwrap(), u32::MAX);
    assert_eq!(der::small_integer(&[0x01, 0, 0, 0, 0]).unwrap_err(), Error::BadInteger);
    assert_eq!(der::small_integer(&[0x80]).unwrap_err(), Error::BadInteger);
}

#[test]
fn booleans_are_ff_or_00() {
    assert_eq!(der::boolean(&[0xFF]), Ok(true));
    assert_eq!(der::boolean(&[0x00]), Ok(false));
    assert_eq!(der::boolean(&[0x01]).unwrap_err(), Error::BadBoolean);
    assert_eq!(der::boolean(&[]).unwrap_err(), Error::BadBoolean);
    assert_eq!(der::boolean(&[0xFF, 0xFF]).unwrap_err(), Error::BadBoolean);
    assert_eq!(der::null(&[]), Ok(()));
    assert_eq!(der::null(&[0]).unwrap_err(), Error::BadNull);
}

#[test]
fn identifiers_have_no_padded_or_unfinished_arc() {
    assert!(der::oid(&[0x2A, 0x86, 0x48]).is_ok());
    assert_eq!(der::oid(&[]).unwrap_err(), Error::BadOid);
    assert_eq!(der::oid(&[0x2A, 0x80, 0x01]).unwrap_err(), Error::BadOid);
    assert_eq!(der::oid(&[0x80, 0x01]).unwrap_err(), Error::BadOid);
    assert_eq!(der::oid(&[0x2A, 0x86]).unwrap_err(), Error::BadOid);
    assert_eq!(der::oid(&[0x86]).unwrap_err(), Error::BadOid);
    assert_eq!(der::oid(&[0x2A; 33]).unwrap_err(), Error::BadOid);
    assert!(der::oid(&[0x2A; 32]).is_ok());
}

#[test]
fn bit_strings_have_zero_unused_bits_and_an_empty_one_has_none() {
    assert_eq!(der::bit_string(&[0, 0xAB]).unwrap(), (0, &[0xAB][..]));
    assert_eq!(der::bit_string(&[4, 0xB0]).unwrap(), (4, &[0xB0][..]));
    assert_eq!(der::bit_string(&[0]).unwrap(), (0, &[][..]));
    assert_eq!(der::bit_string(&[]).unwrap_err(), Error::BadBitString);
    assert_eq!(der::bit_string(&[8, 0x00]).unwrap_err(), Error::BadBitString);
    assert_eq!(der::bit_string(&[1]).unwrap_err(), Error::BadBitString);
    assert_eq!(der::bit_string(&[4, 0xB1]).unwrap_err(), Error::BadBitString);
    assert_eq!(der::bit_string(&[1, 0x01]).unwrap_err(), Error::BadBitString);
    assert_eq!(der::bit_string_bytes(&[1, 0x80]).unwrap_err(), Error::BadBitString);
}
