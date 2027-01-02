use super::*;

/// The key of RFC 7515, appendix A.2, without its private half.
const RSA_N: &str = "ofgWCuLjybRlzo0tZWJjNiuSfb4p4fAkd_wWJcyQoTbji9k0l8W26mPddxHmfHQp-Vaw-4qPCJrcS2mJPMEzP1Pt0Bm4d4QlL-yRT-SFd2lZS-pCgNMsD1W_YpRPEwOWvG6b32690r2jZ47soMZo9wGzjb_7OMg0LOL-bSf63kpaSHSXndS5z5rexMdbBYUsLA9e-KXBdQOS-UTo7WTBEMa2R2CapHg665xsmtdVMTBQY4uDZlxvb3qCo5ZwKh9kG4LT6_I5IhlJH7aGhyxXFvUK-DWNmoudF8NAco9_h9iaGNj8q2ethFkMLs91kzk2PAcDTW9gb54h4FRWyuXpoQ";
/// The signing input and the signature of appendix A.2 (RS256).
const RS256_SIGNED: &str = "eyJhbGciOiJSUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ";
const RS256_SIGNATURE: &str = "cC4hiUPoj9Eetdgtv3hF80EGrhuB__dzERat0XF9g2VtQgr9PJbu3XOiZj5RZmh7AAuHIm4Bh-0Qc_lF5YKt_O8W2Fp5jujGbds9uJdbF9CUAr7t1dnZcAcQjbKBYNX4BAynRFdiuB--f_nZLgrnbyTyWzO75vRK5h6xBArLIARNPvkSjtQBMHlb1L07Qe7K0GarZRmB_eSN9383LcOLn6_dO--xi12jzDwusC-eOkHWEsqtFZESc6BfI7noOPqvhJ1phCnvWh6IeYI2w9QOYEUipUTI8np6LbgGY9Fs98rqVt5AXLIhWkWywlVmtVrBp0igcN_IoypGlUPQGe77Rw";
/// The key, the signing input and the signature of appendix A.3 (ES256).
const EC_X: &str = "f83OJ3D2xF1Bg8vub9tLe1gHMzV76e8Tus9uPHvRVEU";
const EC_Y: &str = "x_FEzRu9m36HLN_tue659LNpXW6pCyStikYjKIWI5a0";
const ES256_SIGNED: &str = "eyJhbGciOiJFUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ";
const ES256_SIGNATURE: &str = "DtEhU3ljbEg8L38VWAfUAqOyKAM6-Xx-F4GawxaepmXFCgfTjDxw5djxLa8ISlSApmWQxfKTUJqPP3-Kg6NU1Q";
/// RFC 7517, appendix A.1: an EC key for encryption and an RSA key for RS256.
const RFC_7517_SET: &str = r#"{"keys":[
{"kty":"EC","crv":"P-256","x":"MKBCTNIcKUSDii11ySs3526iDZ8AiTo7Tu6KPAqv7D4","y":"4Etl6SRW2YiLUrN5vfvVHuhp7x8PxltmWWlbbM4IFyM","use":"enc","kid":"1"},
{"kty":"RSA","n":"0vx7agoebGcQSuuPiLJXZptN9nndrQmbXEps2aiAFbWhM78LhWx4cbbfAAtVT86zwu1RK7aPFFxuhDR1L6tSoc_BJECPebWKRXjBZCiFV4n3oknjhMstn64tZ_2W-5JsGY4Hc5n9yBXArwl93lqt7_RN5w6Cf0h4QyQ5v-65YGjQR0_FDW2QvzqY368QQMicAtaSqzs8KJZgnYb9c7d0zgdAZHzu6qMQvRL5hajrn1n91CbOpbISD08qNLyrdkt-bFTWhAI4vMQFh6WeZu0fM4lFd2NcRwr3XPksINHaQ-G_xBniIqbw0Ls1jF44-csFCur-kEgU8awapJzKnqDKgw","e":"AQAB","alg":"RS256","kid":"2011-04-29"}]}"#;

fn rsa_key(more: &str) -> String {
    format!(r#"{{"kty":"RSA","n":"{RSA_N}","e":"AQAB"{more}}}"#)
}

fn ec_key(more: &str) -> String {
    format!(r#"{{"kty":"EC","crv":"P-256","x":"{EC_X}","y":"{EC_Y}"{more}}}"#)
}

fn set(keys: &[String]) -> Result<KeySet, SetError> {
    KeySet::from_json(&format!(r#"{{"keys":[{}]}}"#, keys.join(",")))
}

fn rs256(keys: &KeySet, kid: Option<&str>) -> Result<(), SignatureError> {
    keys.verify(Algorithm::Rs256, kid, RS256_SIGNED.as_bytes(), &base64url::decode(RS256_SIGNATURE).unwrap())
}

fn es256(keys: &KeySet, kid: Option<&str>) -> Result<(), SignatureError> {
    keys.verify(Algorithm::Es256, kid, ES256_SIGNED.as_bytes(), &base64url::decode(ES256_SIGNATURE).unwrap())
}

#[test]
fn the_rs256_and_es256_examples_of_rfc_7515_verify() {
    assert_eq!(rs256(&set(&[rsa_key("")]).unwrap(), None), Ok(()));
    assert_eq!(es256(&set(&[ec_key("")]).unwrap(), None), Ok(()));
}

#[test]
fn a_changed_message_or_signature_does_not_verify() {
    let keys = set(&[rsa_key(r#","kid":"r""#), ec_key(r#","kid":"e""#)]).unwrap();
    for (algorithm, kid, signed, signature) in [
        (Algorithm::Rs256, "r", RS256_SIGNED, RS256_SIGNATURE),
        (Algorithm::Es256, "e", ES256_SIGNED, ES256_SIGNATURE),
    ] {
        let good = base64url::decode(signature).unwrap();
        assert_eq!(keys.verify(algorithm, Some(kid), signed.as_bytes(), &good), Ok(()));
        for i in 0..good.len() {
            let mut bad = good.clone();
            bad[i] ^= 1;
            assert_eq!(keys.verify(algorithm, Some(kid), signed.as_bytes(), &bad), Err(SignatureError::BadSignature), "byte {i}");
        }
        let other = signed.replacen('e', "f", 1);
        assert_eq!(keys.verify(algorithm, Some(kid), other.as_bytes(), &good), Err(SignatureError::BadSignature));
        for wrong in [&good[..good.len() - 1], &[], &[&good[..], &[0]].concat()] {
            assert_eq!(keys.verify(algorithm, Some(kid), signed.as_bytes(), wrong), Err(SignatureError::BadSignature));
        }
    }
}

#[test]
fn an_es256_signature_in_der_is_refused() {
    let raw: [u8; 64] = base64url::decode(ES256_SIGNATURE).unwrap().try_into().unwrap();
    let der = p256::Signature::from_bytes(&raw).unwrap().to_der();
    let keys = set(&[ec_key("")]).unwrap();
    assert_eq!(keys.verify(Algorithm::Es256, None, ES256_SIGNED.as_bytes(), &der), Err(SignatureError::BadSignature));
}

#[test]
fn the_key_is_chosen_by_its_kid_and_its_type() {
    // The same kid on both types: the algorithm decides.
    let keys = set(&[rsa_key(r#","kid":"a""#), ec_key(r#","kid":"a""#), ec_key(r#","kid":"b""#)]).unwrap();
    assert_eq!(rs256(&keys, Some("a")), Ok(()));
    assert_eq!(es256(&keys, Some("a")), Ok(()));
    // Known, and of the other type.
    assert_eq!(rs256(&keys, Some("b")), Err(SignatureError::UnknownKey));
    for kid in ["", "A", "c"] {
        assert_eq!(rs256(&keys, Some(kid)), Err(SignatureError::UnknownKey), "{kid:?}");
    }
}

#[test]
fn a_kid_that_another_key_has_does_not_borrow_the_right_key() {
    let other = RFC_7517_SET.replace("2011-04-29", "other");
    let other = other.split_once("},
").unwrap().1.trim_end_matches("]}").to_string();
    let keys = set(&[other, rsa_key(r#","kid":"right""#)]).unwrap();
    assert_eq!(rs256(&keys, Some("right")), Ok(()));
    assert_eq!(rs256(&keys, Some("other")), Err(SignatureError::BadSignature));
}

#[test]
fn without_a_kid_the_set_must_list_one_key() {
    assert_eq!(rs256(&set(&[rsa_key(r#","kid":"a""#)]).unwrap(), None), Ok(()));
    // Keys that are left out count too: the document has several.
    assert_eq!(rs256(&set(&[rsa_key(""), ec_key("")]).unwrap(), None), Err(SignatureError::UnknownKey));
    assert_eq!(rs256(&set(&[rsa_key(""), r#"{"kty":"oct"}"#.to_string()]).unwrap(), None), Err(SignatureError::UnknownKey));
}

#[test]
fn the_set_of_rfc_7517_gives_its_signing_key_only() {
    let keys = KeySet::from_json(RFC_7517_SET).unwrap();
    assert_eq!(rs256(&keys, Some("2011-04-29")), Err(SignatureError::BadSignature));
    assert_eq!(es256(&keys, Some("1")), Err(SignatureError::UnknownKey));
}

#[test]
fn a_key_for_something_else_is_left_out() {
    let good = [
        rsa_key(r#","use":"sig","alg":"RS256","key_ops":["verify"],"x5t":"ignored""#),
        ec_key(r#","use":"sig","alg":"ES256","key_ops":["sign","verify"]"#),
    ];
    for key in good {
        assert!(set(&[key]).is_ok());
    }
    let bad = [
        rsa_key(r#","use":"enc""#),
        rsa_key(r#","use":1"#),
        rsa_key(r#","key_ops":["encrypt"]"#),
        rsa_key(r#","key_ops":"verify""#),
        rsa_key(r#","alg":"RS512""#),
        rsa_key(r#","alg":"PS256""#),
        rsa_key(r#","alg":"HS256""#),
        rsa_key(r#","kid":7"#),
        // The private half is public here, so anyone can sign.
        rsa_key(r#","d":"AQAB""#),
        ec_key(r#","d":"AQAB""#),
        ec_key(r#","alg":"RS256""#),
        ec_key("").replace("P-256", "P-384"),
        ec_key("").replace(EC_Y, EC_X),
        ec_key("").replace(EC_X, &EC_X[..42]),
        rsa_key("").replace("AQAB", "AQAA"),
        rsa_key("").replace("AQAB", "AQAB="),
        // 256 bytes at least.
        rsa_key("").replace(RSA_N, &RSA_N[..340]),
        r#"{"kty":"oct","k":"c2VjcmV0"}"#.to_string(),
        r#"{"kty":"RSA"}"#.to_string(),
        "{}".to_string(),
        "7".to_string(),
    ];
    for key in bad {
        assert_eq!(set(&[key.clone()]).unwrap_err(), SetError::NoUsableKey, "{key}");
        // One bad key does not spoil the others.
        assert_eq!(es256(&set(&[key, ec_key(r#","kid":"good""#)]).unwrap(), Some("good")), Ok(()));
    }
}

#[test]
fn a_coordinate_that_is_not_its_full_size_is_left_out() {
    // 31 and 33 bytes together are as long as two whole coordinates.
    let bytes = [base64url::decode(EC_X).unwrap(), base64url::decode(EC_Y).unwrap()].concat();
    let key = ec_key("").replace(EC_X, &base64url::encode(&bytes[..31])).replace(EC_Y, &base64url::encode(&bytes[31..]));
    assert_eq!(set(&[key]).unwrap_err(), SetError::NoUsableKey);
}

#[test]
fn a_document_that_is_not_a_set_is_refused() {
    for text in ["", "[]", "{}", r#"{"keys":{}}"#, r#"{"keys":[]"#, r#"{"keys":[],"keys":[]}"#, "null"] {
        assert_eq!(KeySet::from_json(text).unwrap_err(), SetError::Malformed, "{text}");
    }
    assert_eq!(KeySet::from_json(r#"{"keys":[]}"#).unwrap_err(), SetError::NoUsableKey);
}

#[test]
fn a_huge_document_and_a_long_list_are_refused() {
    let mut keys = vec!["{}".to_string(); MAX_KEYS - 1];
    keys.push(ec_key(""));
    assert!(set(&keys).is_ok());
    keys.push("{}".to_string());
    assert_eq!(set(&keys).unwrap_err(), SetError::TooLarge);
    let padded = |n: usize| {
        let text = format!(r#"{{"keys":[{}]}}"#, ec_key(""));
        format!("{text}{}", " ".repeat(n - text.len()))
    };
    assert!(KeySet::from_json(&padded(MAX_SET)).is_ok());
    assert_eq!(KeySet::from_json(&padded(MAX_SET + 1)).unwrap_err(), SetError::TooLarge);
}

#[test]
fn only_two_algorithms_have_a_name() {
    assert_eq!(Algorithm::named("RS256"), Some(Algorithm::Rs256));
    assert_eq!(Algorithm::named("ES256"), Some(Algorithm::Es256));
    for name in ["none", "None", "HS256", "rs256", "RS384", "RS512", "PS256", "ES384", "EdDSA", "", "RS256 "] {
        assert_eq!(Algorithm::named(name), None, "{name:?}");
    }
}
