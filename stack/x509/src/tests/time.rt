use crate::error::Error;
use crate::time;
use super::*;

fn utc_time(s: &str) -> Result<i64, Error> {
    time::parse_utc(s.as_bytes())
}

#[test]
fn times_become_unix_seconds() {
    assert_eq!(utc_time("700101000000Z"), Ok(0));
    assert_eq!(utc_time("000101000000Z"), Ok(946_684_800));
    assert_eq!(utc_time("991231235959Z"), Ok(946_684_799));
    assert_eq!(utc_time("380119031407Z"), Ok(2_147_483_647));
    assert_eq!(utc_time("491231235959Z"), Ok(2_524_607_999));
    assert_eq!(utc_time("691231235959Z"), Ok(-1));
    assert_eq!(time::parse_generalized(b"20500101000000Z"), Ok(2_524_608_000));
    assert_eq!(time::parse_generalized(b"21001231235959Z"), Ok(4_133_980_799));
}

#[test]
fn a_two_digit_year_below_fifty_is_20xx_and_the_rest_19xx() {
    assert_eq!(utc_time("490101000000Z"), Ok(2_493_072_000));
    assert_eq!(utc_time("500101000000Z"), Ok(-631_152_000));
}

#[test]
fn a_generalized_time_is_read_for_any_year_from_1950() {
    // RFC 5280 wants one only from 2050, but a Mozilla root has 2011 and 2046 as one.
    assert_eq!(time::parse_generalized(b"20461006083956Z"), Ok(2_422_427_996));
    assert_eq!(time::parse_generalized(b"19500101000000Z"), Ok(-631_152_000));
    assert_eq!(time::parse_generalized(b"19491231235959Z").unwrap_err(), Error::BadTime);
    assert_eq!(time::parse_generalized(b"00000101000000Z").unwrap_err(), Error::BadTime);
    assert!(time::parse_generalized(b"20500101000000Z").is_ok());
}

#[test]
fn a_time_must_be_a_date_that_exists() {
    // Leap days: 2024 and 2000 have one, 2023 and 2100 do not.
    assert!(utc_time("240229000000Z").is_ok());
    assert!(utc_time("000229000000Z").is_ok());
    assert_eq!(utc_time("230229000000Z").unwrap_err(), Error::BadTime);
    assert_eq!(time::parse_generalized(b"21000229000000Z").unwrap_err(), Error::BadTime);
    assert_eq!(time::parse_generalized(b"20230229000000Z").unwrap_err(), Error::BadTime);
    assert!(time::parse_generalized(b"20560229000000Z").is_ok());
    assert_eq!(utc_time("240431000000Z").unwrap_err(), Error::BadTime);
    assert!(utc_time("240430000000Z").is_ok());
    assert_eq!(utc_time("241301000000Z").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("240001000000Z").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("240100000000Z").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("240101240000Z").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("240101006000Z").unwrap_err(), Error::BadTime);
    // No leap second: RFC 5280 gives seconds as 00 to 59.
    assert_eq!(utc_time("240101000060Z").unwrap_err(), Error::BadTime);
    assert!(utc_time("240101235959Z").is_ok());
}

#[test]
fn a_time_has_exactly_the_form_of_rfc_5280() {
    assert_eq!(utc_time("2401010000Z").unwrap_err(), Error::BadTime); // no seconds
    assert_eq!(utc_time("240101000000").unwrap_err(), Error::BadTime); // no Z
    assert_eq!(utc_time("240101000000+0100").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("240101000000.5Z").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("24010100000AZ").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("240101000000X").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("+40101000000Z").unwrap_err(), Error::BadTime);
    assert_eq!(utc_time("").unwrap_err(), Error::BadTime);
    assert_eq!(time::parse_generalized(b"2050010100000Z").unwrap_err(), Error::BadTime);
    assert_eq!(time::parse(read_one(&tlv(0x04, b"x")).unwrap()).unwrap_err(), Error::UnexpectedTag);
}
