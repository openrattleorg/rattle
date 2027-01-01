use super::*;
use crypto::{hmac_sha256, p256};

/// The four signed ID tokens of OpenID Connect Core 1.0, appendix A (A.2,
/// A.3, A.4 and A.6), and the RSA key of A.7.
const SPEC_TOKENS: [&str; 4] = [
    "eyJraWQiOiIxZTlnZGs3IiwiYWxnIjoiUlMyNTYifQ.ewogImlzcyI6ICJodHRwczovL3NlcnZlci5leGFtcGxlLmNvbSIsCiAic3ViIjogIjI0ODI4OTc2MTAwMSIsCiAiYXVkIjogInM2QmhkUmtxdDMiLAogIm5vbmNlIjogIm4tMFM2X1d6QTJNaiIsCiAiZXhwIjogMTMxMTI4MTk3MCwKICJpYXQiOiAxMzExMjgwOTcwLAogIm5hbWUiOiAiSmFuZSBEb2UiLAogImdpdmVuX25hbWUiOiAiSmFuZSIsCiAiZmFtaWx5X25hbWUiOiAiRG9lIiwKICJnZW5kZXIiOiAiZmVtYWxlIiwKICJiaXJ0aGRhdGUiOiAiMDAwMC0xMC0zMSIsCiAiZW1haWwiOiAiamFuZWRvZUBleGFtcGxlLmNvbSIsCiAicGljdHVyZSI6ICJodHRwOi8vZXhhbXBsZS5jb20vamFuZWRvZS9tZS5qcGciCn0.NTibBYW_ZoNHGm4ZrWCqYA9oJaxr1AVrJCze6FEcac4t_EOQiJFbD2nVEPkUXPuMshKjjTn7ESLIFUnfHq8UKTGibIC8uqrBgQAcUQFMeWeg-PkLvDTHk43Dn4_aNrxhmWwMNQfkjqx3wd2Fvta9j8yG2Qn790Gwb5psGcmBhqMJUUnFrGpyxQDhFIzzodmPokM7tnUxBNj-JuES_4CE-BvZICH4jKLp0TMu-WQsVst0ss-vY2RPdU1MzL59mq_eKk8Rv9XhxIr3WteA2ZlrgVyT0cwH3hlCnRUsLfHtIEb8k1Y_WaqKUu3DaKPxqRi6u0rN7RO2uZYPzC454xe-mg",
    "eyJraWQiOiIxZTlnZGs3IiwiYWxnIjoiUlMyNTYifQ.ewogImlzcyI6ICJodHRwczovL3NlcnZlci5leGFtcGxlLmNvbSIsCiAic3ViIjogIjI0ODI4OTc2MTAwMSIsCiAiYXVkIjogInM2QmhkUmtxdDMiLAogIm5vbmNlIjogIm4tMFM2X1d6QTJNaiIsCiAiZXhwIjogMTMxMTI4MTk3MCwKICJpYXQiOiAxMzExMjgwOTcwLAogImF0X2hhc2giOiAiNzdRbVVQdGpQZnpXdEYyQW5wSzlSUSIKfQ.kdqTmftlaXg5WBYBr1wkxhkqCGZPc0k8vTiV5g2jj67jQ7XkrDamYx2bOkZLdZrpMPIzkdYB1nZI_G8vQGQuamRhJcEIt21kblGPZ-yhEhdkAiZIZLu38rChalDS2Mh0glE_rke5XXRhmqqoEFFdziFdnO3p61-7y51co84OEAZvARSINQaOWIzvioRfs4zwIFOaT33Vpxfqr8HDyh31zo9eBW2dSQuCa071z0ENWChWoPliK1JCo_Bk9eDg2uwo2ZwhsvHzj6TMQ0lYOTzufSlSmXIKfjlOsb3nftQeR697_hA-nMZyAdL8_NRfaC37XnAbW8WB9wCfECp7cuNuOg",
    "eyJraWQiOiIxZTlnZGs3IiwiYWxnIjoiUlMyNTYifQ.ewogImlzcyI6ICJodHRwczovL3NlcnZlci5leGFtcGxlLmNvbSIsCiAic3ViIjogIjI0ODI4OTc2MTAwMSIsCiAiYXVkIjogInM2QmhkUmtxdDMiLAogIm5vbmNlIjogIm4tMFM2X1d6QTJNaiIsCiAiZXhwIjogMTMxMTI4MTk3MCwKICJpYXQiOiAxMzExMjgwOTcwLAogImNfaGFzaCI6ICJMRGt0S2RvUWFrM1BrMGNuWHhDbHRBIgp9.MRPihYtNIcwKTZ_mcMSPfreVytGR4jfl1Tzbv4tH5Jr4WqONs2lUWrIEpZ2joKbZfAGlouAqwqSYpfR3FQYKYvdgnZ3kjIJ_5M4fAARXHVSciGyhfqB-OhDUMXSHzFHiGKNY9TKSgRfiXf_314WRujpqaDtj2uoXbppobYXvAZIxWtsOein0-t91LDS39EW4frNWAopKTBBi_XJPlpLVynWTDvNleEBP6UxIMgYJBKlqsP7RGfHTGk3ReXDacR7RGZlIVGa-0qRyDzvNqD7xfu9aYufUP0oBGqdBGgFVNmwJ7rmB0gdPtC2eJsXq9svCgBBfhRQZxhx1iLJjNc9nSw",
    "eyJraWQiOiIxZTlnZGs3IiwiYWxnIjoiUlMyNTYifQ.ewogImlzcyI6ICJodHRwczovL3NlcnZlci5leGFtcGxlLmNvbSIsCiAic3ViIjogIjI0ODI4OTc2MTAwMSIsCiAiYXVkIjogInM2QmhkUmtxdDMiLAogIm5vbmNlIjogIm4tMFM2X1d6QTJNaiIsCiAiZXhwIjogMTMxMTI4MTk3MCwKICJpYXQiOiAxMzExMjgwOTcwLAogImF0X2hhc2giOiAiNzdRbVVQdGpQZnpXdEYyQW5wSzlSUSIsCiAiY19oYXNoIjogIkxEa3RLZG9RYWszUGswY25YeENsdEEiCn0.A2OhhJzbUNaCbNLqNaqetGLJoxB3ujVbq_HLYSOWgWCJ3-B__YxlqIg8gpeL0VhvrWX0mwz7w_pGTRN4JdgsI0xAlT5fob1ZPnrazgonSyzaXcg2bgD896SsBSlG_8JX6JKaztXifn8k2gy65Me-sMyQrRF8xv_q1CeC871sZpMjJzy5nx65BTI17vcXjntZHADv6o2CrHrEdHp8xSlnTLiiIqgDOmKlpkeqqOBK6dqa4rXZlSqMAUm1LYZmtb2D8sHvQsxTbWlBkX7VZaTSqMJ487s4ZIEea8Bw4KGVOntQue4VhBjBnQ4bQKhB_47DxlWpSyOWdy3cer_zxKrfvw",
];
const SPEC_KEY_N: &str = "w7Zdfmece8iaB0kiTY8pCtiBtzbptJmP28nSWwtdjRu0f2GFpajvWE4VhfJAjEsOcwYzay7XGN0b-X84BfC8hmCTOj2b2eHT7NsZegFPKRUQzJ9wW8ipn_aDJWMGDuB1XyqT1E7DYqjUCEOD1b4FLpy_xPn6oV_TYOfQ9fZdbE5HGxJUzekuGcOKqOQ8M7wfYHhHHLxGpQVgL0apWuP2gDDOdTtpuld4D2LK1MZK99s9gaSjRHE8JDb1Z4IGhEcEyzkxswVdPndUWzfvWBBWXWxtSUvQGBRkuy1BHOa4sP6FKjWEeeF7gm7UMs2Nm2QUgNZw6xvEDGaLk4KASdIxRQ";

const NOW: u64 = 1_311_281_000;
const ISSUER: &str = "https://server.example.com";
const CLIENT: &str = "s6BhdRkqt3";
const NONCE: &str = "n-0S6_WzA2Mj";

fn expected() -> Expected<'static> {
    Expected::new(ISSUER, CLIENT, NONCE)
}

fn spec_keys() -> KeySet {
    KeySet::from_json(&format!(r#"{{"keys":[{{"kty":"RSA","kid":"1e9gdk7","n":"{SPEC_KEY_N}","e":"AQAB"}}]}}"#)).unwrap()
}

// ---- our own tokens, signed with ES256 ----

fn signer() -> p256::SigningKey {
    p256::SigningKey::from_bytes(&[7; 32]).unwrap()
}

fn keys() -> KeySet {
    let point = signer().public_key();
    let (x, y) = (base64url::encode(&point[1..33]), base64url::encode(&point[33..]));
    KeySet::from_json(&format!(r#"{{"keys":[{{"kty":"EC","crv":"P-256","kid":"k1","x":"{x}","y":"{y}"}}]}}"#)).unwrap()
}

fn signed(header: &str, claims: &str) -> String {
    let input = format!("{}.{}", base64url::encode(header.as_bytes()), base64url::encode(claims.as_bytes()));
    let signature = signer().sign(input.as_bytes()).to_bytes();
    format!("{input}.{}", base64url::encode(&signature))
}

const HEADER: &str = r#"{"alg":"ES256","kid":"k1"}"#;
const CLAIMS: &str = r#"{"iss":"https://server.example.com","sub":"24400320","aud":"s6BhdRkqt3","nonce":"n-0S6_WzA2Mj","exp":1311281970,"iat":1311280970}"#;

/// What a token with `CLAIMS`, one part of it replaced, gives.
fn with(old: &str, new: &str) -> Result<IdToken, Failure> {
    assert_eq!(CLAIMS.matches(old).count(), 1, "{old}");
    verify(&keys(), &signed(HEADER, &CLAIMS.replace(old, new)), NOW, &expected())
}

fn with_header(header: &str) -> Result<IdToken, Failure> {
    verify(&keys(), &signed(header, CLAIMS), NOW, &expected())
}

/// Cutting the signed part out of the token is not an index that can fail, even for parts that are not ASCII.
#[test]
fn a_token_of_parts_that_are_not_ascii_is_malformed_and_never_a_panic() {
    for bad in ["é.é.é", "é.é.", "..é", "a.é.b", "\u{1F600}.\u{1F600}.\u{1F600}", "é.é.é.é"] {
        assert_eq!(verify(&keys(), bad, NOW, &expected()), Err(Failure::Malformed), "{bad}");
    }
    // The part that was signed is exactly header, dot and payload.
    assert!(with("24400320", "24400320").is_ok());
}

#[test]
fn the_examples_of_openid_connect_core_verify() {
    for token in SPEC_TOKENS {
        let id = verify(&spec_keys(), token, NOW, &expected()).unwrap();
        assert_eq!(id.subject(), "248289761001");
        assert_eq!(id.claim("iss").and_then(Value::as_str), Some(ISSUER));
    }
    let id = verify(&spec_keys(), SPEC_TOKENS[0], NOW, &expected()).unwrap();
    assert_eq!(id.claim("name").and_then(Value::as_str), Some("Jane Doe"));
    assert_eq!(id.claim("no such claim"), None);
}

#[test]
fn an_example_for_another_issuer_client_nonce_or_time_is_refused() {
    let check = |now, expected: Expected| verify(&spec_keys(), SPEC_TOKENS[0], now, &expected).unwrap_err();
    assert_eq!(check(NOW, Expected { issuer: Issuer::One("https://server.example.com/"), ..expected() }), Failure::Issuer);
    assert_eq!(check(NOW, Expected { client_id: "s6BhdRkqt", ..expected() }), Failure::Audience);
    assert_eq!(check(NOW, Expected { nonce: Some("n-0S6_WzA2Mk"), ..expected() }), Failure::Nonce);
    assert_eq!(check(NOW, Expected { nonce: None, ..expected() }), Failure::Nonce);
    assert_eq!(check(1_311_281_970 + 30, expected()), Failure::Expired);
}

#[test]
fn a_token_with_any_character_changed_is_refused() {
    let token = signed(HEADER, CLAIMS);
    assert!(verify(&keys(), &token, NOW, &expected()).is_ok());
    for i in 0..token.len() {
        for other in ["A", "B", ".", "=", " "] {
            let mut bad = token.clone();
            bad.replace_range(i..i + 1, other);
            if bad != token {
                assert!(verify(&keys(), &bad, NOW, &expected()).is_err(), "character {i} as {other:?}");
            }
        }
    }
}

#[test]
fn alg_none_is_refused_with_and_without_a_signature() {
    // RFC 7519, section 6.1.
    let unsecured = "eyJhbGciOiJub25lIn0.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.";
    assert_eq!(verify(&keys(), unsecured, NOW, &expected()), Err(Failure::Algorithm));
    for alg in ["none", "None", "NONE", ""] {
        let header = format!(r#"{{"alg":"{alg}","kid":"k1"}}"#);
        let token = signed(&header, CLAIMS);
        assert_eq!(verify(&keys(), &token, NOW, &expected()), Err(Failure::Algorithm));
        let bare = &token[..token.rfind('.').unwrap() + 1];
        assert_eq!(verify(&keys(), bare, NOW, &expected()), Err(Failure::Algorithm));
    }
    for header in [r#"{"kid":"k1"}"#, r#"{"alg":null,"kid":"k1"}"#, r#"{"alg":["ES256"],"kid":"k1"}"#] {
        assert_eq!(with_header(header), Err(Failure::Algorithm), "{header}");
    }
}

#[test]
fn a_public_key_used_as_an_hs256_key_is_refused() {
    let modulus = base64url::decode(SPEC_KEY_N).unwrap();
    for secret in [&modulus[..], SPEC_KEY_N.as_bytes(), CLIENT.as_bytes()] {
        for alg in ["HS256", "HS384", "HS512"] {
            let header = format!(r#"{{"alg":"{alg}","kid":"1e9gdk7"}}"#);
            let input = format!("{}.{}", base64url::encode(header.as_bytes()), base64url::encode(CLAIMS.as_bytes()));
            let token = format!("{input}.{}", base64url::encode(&hmac_sha256(secret, input.as_bytes())));
            assert_eq!(verify(&spec_keys(), &token, NOW, &expected()), Err(Failure::Algorithm));
        }
    }
}

#[test]
fn an_algorithm_that_is_not_the_keys_own_finds_no_key() {
    assert_eq!(with_header(r#"{"alg":"RS256","kid":"k1"}"#), Err(Failure::UnknownKey));
}

#[test]
fn any_crit_is_refused() {
    // RFC 7515, appendix E, which has to be refused by every implementation.
    let rfc = "eyJhbGciOiJub25lIiwNCiAiY3JpdCI6WyJodHRwOi8vZXhhbXBsZS5jb20vVU5ERUZJTkVEIl0sDQogImh0dHA6Ly9leGFtcGxlLmNvbS9VTkRFRklORUQiOnRydWUNCn0.RkFJTA.";
    assert!(verify(&keys(), rfc, NOW, &expected()).is_err());
    for crit in [r#"["http://example.invalid/UNDEFINED"]"#, r#"["exp"]"#, r#"["b64"]"#, "[]", "null"] {
        let header = format!(r#"{{"alg":"ES256","kid":"k1","crit":{crit},"b64":true}}"#);
        assert_eq!(with_header(&header), Err(Failure::Header), "{crit}");
    }
}

#[test]
fn another_kind_of_token_is_refused_by_its_typ() {
    for typ in ["JWT", "jwt"] {
        assert!(with_header(&format!(r#"{{"alg":"ES256","kid":"k1","typ":"{typ}"}}"#)).is_ok());
    }
    for typ in [r#""at+jwt""#, r#""logout+jwt""#, r#""""#, "1", "null"] {
        assert_eq!(with_header(&format!(r#"{{"alg":"ES256","kid":"k1","typ":{typ}}}"#)), Err(Failure::Header), "{typ}");
    }
}

#[test]
fn a_kid_that_is_unknown_is_told_apart_from_a_bad_signature() {
    assert_eq!(with_header(r#"{"alg":"ES256","kid":"k2"}"#), Err(Failure::UnknownKey));
    assert_eq!(with_header(r#"{"alg":"ES256","kid":1}"#), Err(Failure::Header));
    // One key in the set, so a token may leave the kid out.
    assert!(with_header(r#"{"alg":"ES256"}"#).is_ok());
    let token = signed(HEADER, CLAIMS);
    let zeros = format!("{}.{}", token.rsplit_once('.').unwrap().0, base64url::encode(&[0; 64]));
    assert_eq!(verify(&keys(), &zeros, NOW, &expected()), Err(Failure::BadSignature));
}

#[test]
fn a_key_in_the_header_is_never_used() {
    let other = p256::SigningKey::from_bytes(&[9; 32]).unwrap();
    let point = other.public_key();
    let (x, y) = (base64url::encode(&point[1..33]), base64url::encode(&point[33..]));
    let header = format!(r#"{{"alg":"ES256","kid":"k1","jwk":{{"kty":"EC","crv":"P-256","x":"{x}","y":"{y}"}},"jku":"https://attacker.example/keys"}}"#);
    let input = format!("{}.{}", base64url::encode(header.as_bytes()), base64url::encode(CLAIMS.as_bytes()));
    let token = format!("{input}.{}", base64url::encode(&other.sign(input.as_bytes()).to_bytes()));
    assert_eq!(verify(&keys(), &token, NOW, &expected()), Err(Failure::BadSignature));
}

#[test]
fn the_issuer_has_to_match_byte_for_byte() {
    let iss = r#""iss":"https://server.example.com""#;
    for other in ["https://server.example.com/", "https://SERVER.example.com", "http://server.example.com", "server.example.com", ""] {
        assert_eq!(with(iss, &format!(r#""iss":"{other}""#)), Err(Failure::Issuer), "{other}");
    }
    assert_eq!(with(iss, r#""ISS":"https://server.example.com""#), Err(Failure::Issuer));
    assert_eq!(with(iss, r#""iss":["https://server.example.com"]"#), Err(Failure::Claims));
}

#[test]
fn the_audience_has_to_be_this_client_alone() {
    let aud = r#""aud":"s6BhdRkqt3""#;
    for good in [r#"["s6BhdRkqt3"]"#, r#"["s6BhdRkqt3","s6BhdRkqt3"]"#] {
        assert!(with(aud, &format!(r#""aud":{good}"#)).is_ok(), "{good}");
    }
    for bad in [r#""other""#, r#""S6BhdRkqt3""#, "[]", r#"["other"]"#, r#"["s6BhdRkqt3","other"]"#, r#"["s6BhdRkqt3",1]"#, "null", "{}"] {
        assert_eq!(with(aud, &format!(r#""aud":{bad}"#)), Err(Failure::Audience), "{bad}");
    }
    assert_eq!(with(aud, r#""other":1"#), Err(Failure::Audience));
}

#[test]
fn an_authorized_party_is_this_client_or_one_that_was_named() {
    let aud = r#""aud":"s6BhdRkqt3""#;
    assert!(with(aud, r#""aud":"s6BhdRkqt3","azp":"s6BhdRkqt3""#).is_ok());
    let mobile = r#""aud":"s6BhdRkqt3","azp":"mobile""#;
    assert_eq!(with(aud, mobile), Err(Failure::Audience));
    let token = signed(HEADER, &CLAIMS.replace(aud, mobile));
    let named = |parties| verify(&keys(), &token, NOW, &Expected { authorized_parties: parties, ..expected() });
    assert!(named(&["desktop", "mobile"]).is_ok());
    assert_eq!(named(&["desktop"]), Err(Failure::Audience));
    assert_eq!(with(aud, r#""aud":"s6BhdRkqt3","azp":1"#), Err(Failure::Claims));
}

#[test]
fn a_nonce_that_is_missing_or_not_asked_for_is_refused() {
    let nonce = r#""nonce":"n-0S6_WzA2Mj""#;
    assert_eq!(with(nonce, r#""other":1"#), Err(Failure::Nonce));
    assert_eq!(with(nonce, r#""nonce":"""#), Err(Failure::Nonce));
    assert_eq!(with(nonce, r#""nonce":null"#), Err(Failure::Claims));
    let none = Expected { nonce: None, ..expected() };
    assert_eq!(verify(&keys(), &signed(HEADER, CLAIMS), NOW, &none), Err(Failure::Nonce));
    assert!(verify(&keys(), &signed(HEADER, &CLAIMS.replace(nonce, r#""other":1"#)), NOW, &none).is_ok());
}

#[test]
fn a_token_ends_at_its_exp_and_the_leeway() {
    let token = signed(HEADER, CLAIMS);
    let at = |now, leeway| verify(&keys(), &token, now, &Expected { leeway, ..expected() }).err();
    assert_eq!(at(1_311_281_969, 0), None);
    assert_eq!(at(1_311_281_970, 0), Some(Failure::Expired));
    assert_eq!(at(1_311_281_999, 30), None);
    assert_eq!(at(1_311_282_000, 30), Some(Failure::Expired));
    assert_eq!(at(u64::MAX, 0), Some(Failure::Expired));
}

#[test]
fn a_token_from_the_future_is_refused() {
    let token = signed(HEADER, CLAIMS);
    let at = |now| verify(&keys(), &token, now, &expected()).err();
    assert_eq!(at(1_311_280_970 - 30), None);
    assert_eq!(at(1_311_280_970 - 31), Some(Failure::NotYet));
    assert!(with(r#""iat":"#, &format!(r#""nbf":{},"iat":"#, NOW + 30)).is_ok());
    assert_eq!(with(r#""iat":"#, &format!(r#""nbf":{},"iat":"#, NOW + 31)), Err(Failure::NotYet));
}

#[test]
fn max_age_needs_a_recent_auth_time() {
    let at = |auth_time: &str, max_age| {
        let token = signed(HEADER, &CLAIMS.replace(r#""iat":"#, &format!(r#"{auth_time}"iat":"#)));
        verify(&keys(), &token, NOW, &Expected { max_age, ..expected() }).err()
    };
    let ago = |seconds: u64| format!(r#""auth_time":{},"#, NOW - seconds);
    assert_eq!(at(&ago(330), Some(300)), None);
    assert_eq!(at(&ago(331), Some(300)), Some(Failure::TooOld));
    assert_eq!(at(&ago(331), None), None);
    assert_eq!(at(&ago(331), Some(u64::MAX)), None);
    assert_eq!(at("", Some(300)), Some(Failure::Claims));
    assert_eq!(at(&format!(r#""auth_time":{},"#, NOW + 31), Some(300)), Some(Failure::NotYet));
}

#[test]
fn a_required_claim_that_is_missing_or_of_another_type_is_refused() {
    for (claim, others) in [
        (r#""sub":"24400320""#, &[r#""sub":"""#, r#""sub":24400320"#, r#""sub":"é""#, r#""sub":null"#][..]),
        (r#""exp":1311281970"#, &[r#""exp":"1311281970""#, r#""exp":1311281970.5"#, r#""exp":-1"#, r#""exp":1e300"#, r#""exp":null"#]),
        (r#""iat":1311280970"#, &[r#""iat":"1311280970""#, r#""iat":true"#]),
    ] {
        assert_eq!(with(claim, r#""other":1"#), Err(Failure::Claims), "without {claim}");
        for other in others {
            assert_eq!(with(claim, other), Err(Failure::Claims), "{other}");
        }
    }
    let sub = |n: usize| with(r#""sub":"24400320""#, &format!(r#""sub":"{}""#, "s".repeat(n)));
    assert!(sub(MAX_SUBJECT).is_ok());
    assert_eq!(sub(MAX_SUBJECT + 1), Err(Failure::Claims));
}

#[test]
fn a_text_that_is_not_a_signed_token_is_malformed() {
    let token = signed(HEADER, CLAIMS);
    let encrypted = format!("{token}.AAAA.AAAA");
    for bad in ["", ".", "..", "...", "a.b", &token[..token.rfind('.').unwrap()], &encrypted, &format!("{token}="), &format!(" {token}")] {
        assert_eq!(verify(&keys(), bad, NOW, &expected()), Err(Failure::Malformed), "{bad}");
    }
    for claims in ["", "[]", "null", r#"{"iss":1,"iss":2}"#, "{"] {
        assert_eq!(verify(&keys(), &signed(HEADER, claims), NOW, &expected()), Err(Failure::Malformed), "{claims}");
    }
    for header in ["", "[]", r#"{"alg":"none","alg":"ES256"}"#] {
        assert_eq!(with_header(header), Err(Failure::Malformed), "{header}");
    }
}

#[test]
fn a_token_that_is_too_long_is_refused() {
    let long = |n: usize| {
        let token = signed(HEADER, &CLAIMS.replace(r#""iat":"#, &format!(r#""x":"{}","iat":"#, "x".repeat(n))));
        (token.len(), verify(&keys(), &token, NOW, &expected()).err())
    };
    let (len, result) = long(11_900);
    assert!(len <= MAX_ID_TOKEN && len > MAX_ID_TOKEN - 300, "{len}");
    assert_eq!(result, None);
    let (len, result) = long(12_200);
    assert!(len > MAX_ID_TOKEN);
    assert_eq!(result, Some(Failure::Malformed));
}

#[test]
fn debug_shows_no_claim() {
    let shown = format!("{:?}", verify(&spec_keys(), SPEC_TOKENS[0], NOW, &expected()).unwrap());
    assert_eq!(shown, "IdToken(claims hidden)");
}

// ---- issuers with more than one name ----

const PERSONAL: &str = "9188040d-6c67-4c5b-b112-36a304b66dad";
const OTHER_TENANT: &str = "11111111-2222-3333-4444-555555555555";
const TENANTS: Issuer = Issuer::PerTenant { before: "https://login.microsoftonline.com/", after: "/v2.0" };

/// What a token of tenant `tid` with this `iss` gives, signed by a key that
/// the set gives to `key_issuer`.
fn tenant(tid: &str, iss: &str, key_issuer: Option<&str>) -> Result<IdToken, Failure> {
    signed_by_key_of(TENANTS, tid, iss, key_issuer)
}

/// The same for an app that expects `issuer`.
fn signed_by_key_of(issuer: Issuer, tid: &str, iss: &str, key_issuer: Option<&str>) -> Result<IdToken, Failure> {
    let point = signer().public_key();
    let (x, y) = (base64url::encode(&point[1..33]), base64url::encode(&point[33..]));
    let owner = key_issuer.map_or(String::new(), |k| format!(r#","issuer":"{k}""#));
    let keys = KeySet::from_json(&format!(r#"{{"keys":[{{"kty":"EC","crv":"P-256","kid":"k1","x":"{x}","y":"{y}"{owner}}}]}}"#)).unwrap();
    let claims = CLAIMS.replace(ISSUER, iss).replace(r#""sub":"#, &format!(r#"{tid}"sub":"#));
    verify(&keys, &signed(HEADER, &claims), NOW, &Expected { issuer, ..expected() })
}

fn issuer_of(tid: &str) -> String {
    format!("https://login.microsoftonline.com/{tid}/v2.0")
}

#[test]
fn a_provider_with_several_names_is_stored_under_the_first() {
    let names = [ISSUER, "server.example.com"];
    for iss in names {
        let token = signed(HEADER, &CLAIMS.replace(ISSUER, iss));
        let id = verify(&keys(), &token, NOW, &Expected { issuer: Issuer::OneOf(&names), ..expected() }).unwrap();
        assert_eq!(id.issuer(), ISSUER);
        assert_eq!(id.claim("iss").and_then(Value::as_str), Some(iss));
    }
    for (iss, names) in [("https://other.example.com", &names[..]), (ISSUER, &[])] {
        let token = signed(HEADER, &CLAIMS.replace(ISSUER, iss));
        let result = verify(&keys(), &token, NOW, &Expected { issuer: Issuer::OneOf(names), ..expected() });
        assert_eq!(result, Err(Failure::Issuer), "{iss}");
    }
}

#[test]
fn a_tenant_issuer_has_to_fit_the_tid_claim() {
    let tid = |t: &str| format!(r#""tid":"{t}","#);
    let any = issuer_of("{tenantid}");
    let id = tenant(&tid(PERSONAL), &issuer_of(PERSONAL), Some(&any)).unwrap();
    assert_eq!(id.issuer(), issuer_of(PERSONAL));
    assert_eq!(tenant(&tid(OTHER_TENANT), &issuer_of(PERSONAL), Some(&any)), Err(Failure::Issuer));
    assert_eq!(tenant(&tid(OTHER_TENANT), &issuer_of(PERSONAL), Some(&issuer_of(PERSONAL))), Err(Failure::Issuer));
    assert_eq!(tenant("", &issuer_of(PERSONAL), Some(&any)), Err(Failure::Issuer));
    assert_eq!(tenant(r#""tid":1,"#, &issuer_of(PERSONAL), Some(&any)), Err(Failure::Claims));
    // The text around the tenant is compared too.
    let elsewhere = issuer_of(PERSONAL).replace("login.microsoftonline.com", "login.example.com");
    assert_eq!(tenant(&tid(PERSONAL), &elsewhere, Some(&any)), Err(Failure::Issuer));
    assert_eq!(tenant(&tid(PERSONAL), &elsewhere, Some(&elsewhere)), Err(Failure::Issuer));
}

#[test]
fn a_tenant_that_is_not_a_guid_is_refused() {
    let any = issuer_of("{tenantid}");
    for bad in ["", "common", "{tenantid}", "9188040D-6C67-4C5B-B112-36A304B66DAD", "9188040d-6c67-4c5b-b112-36a304b66da", "9188040d-6c67-4c5b-b112-36a304b66dadd", "9188040d06c67-4c5b-b112-36a304b66dad", "9188040d-6c67-4c5b-b112-36a304b66da/"] {
        assert_eq!(tenant(&format!(r#""tid":"{bad}","#), &issuer_of(bad), Some(&any)), Err(Failure::Issuer), "{bad}");
        // Not even with a key that the set gives to this very issuer.
        assert_eq!(tenant(&format!(r#""tid":"{bad}","#), &issuer_of(bad), Some(&issuer_of(bad))), Err(Failure::Issuer), "{bad}");
    }
}

#[test]
fn a_key_of_one_tenant_signs_for_that_tenant_only() {
    let tid = format!(r#""tid":"{PERSONAL}","#);
    assert!(tenant(&tid, &issuer_of(PERSONAL), Some(&issuer_of(PERSONAL))).is_ok());
    assert_eq!(tenant(&tid, &issuer_of(PERSONAL), Some(&issuer_of(OTHER_TENANT))), Err(Failure::Issuer));
    // A set that does not say whose key it is settles nothing.
    assert_eq!(tenant(&tid, &issuer_of(PERSONAL), None), Err(Failure::Issuer));
}

#[test]
fn a_key_of_another_issuer_is_refused_for_one_issuer_too() {
    let (mine, other, any) = (issuer_of(PERSONAL), issuer_of(OTHER_TENANT), issuer_of("{tenantid}"));
    let tid = format!(r#""tid":"{PERSONAL}","#);
    // An app of one organization names one issuer. Its key set lists the keys of all tenants and of single ones.
    let one = |tid: &str, owner: Option<&str>| signed_by_key_of(Issuer::One(&mine), tid, &mine, owner);
    assert!(one(&tid, Some(&mine)).is_ok());
    assert!(one(&tid, Some(&any)).is_ok());
    assert_eq!(one(&tid, Some(&other)), Err(Failure::Issuer));
    assert_eq!(one("", Some(&any)), Err(Failure::Issuer), "no tid says which tenant it is");
    assert_eq!(one(&format!(r#""tid":"{OTHER_TENANT}","#), Some(&any)), Err(Failure::Issuer));
    // Most providers say nothing about it, and have one issuer.
    assert!(one("", None).is_ok());
    // The names of one provider stand for each other.
    let names = [ISSUER, "server.example.com"];
    let several = |owner: &str| signed_by_key_of(Issuer::OneOf(&names), "", ISSUER, Some(owner));
    assert!(several(ISSUER).is_ok() && several("server.example.com").is_ok());
    assert_eq!(several("https://other.example.com"), Err(Failure::Issuer));
}
