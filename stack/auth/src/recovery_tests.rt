//! Tests of `recovery`: the standard's vectors as code texts, the limits,
//! malformed input, and the single-use flow.

use crate::base32;
use crate::recovery::{self, Refused};
use session::base64url;

// ---- the form of a code ----

/// The first ten bytes of the secret of RFC 4226 appendix D, written as
/// base32 (RFC 4648 section 6) without padding: the form of a code.
const CODE: &str = "GEZDGNBVGY3TQOJQ";

/// A salt of a test's own; `generate` draws one for each entry.
const SALT: [u8; recovery::SALT_BYTES] = [7; recovery::SALT_BYTES];

/// A stored text of the right form, whose parts have these lengths.
fn text(salt: usize, hash: usize) -> String {
    format!("$recovery-sha256${}${}", base64url::encode(&vec![0; salt]), base64url::encode(&vec![0; hash]))
}

#[test]
fn a_code_is_ten_random_bytes_as_base32_without_padding() {
    assert_eq!(recovery::CODE_BYTES, 10);
    assert_eq!(recovery::CODE_CHARS, 16);
    assert_eq!(recovery::CODE_CHARS, base32::encoded_len(recovery::CODE_BYTES));
    // The crate's base32 tests write the whole 20-byte RFC 4226 secret as
    // "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", two groups of ten bytes; base32
    // writes each five bytes as eight characters, so the first ten bytes are
    // the first sixteen characters.
    assert_eq!(base32::encode(b"1234567890"), CODE);
    assert_eq!(base32::decode(CODE).as_deref(), Ok(&b"1234567890"[..]));
}

#[test]
fn seal_writes_the_stored_text_of_a_code() {
    let stored = recovery::seal(CODE, &SALT).unwrap();
    // The prefix names the algorithm; then the salt, and HASH_LEN bytes of
    // unpadded base64url.
    let rest = stored.strip_prefix("$recovery-sha256$").unwrap();
    let (salt, hash) = rest.split_once('$').unwrap();
    assert_eq!(base64url::decode(salt).unwrap(), SALT);
    assert_eq!(base64url::decode(hash).unwrap().len(), recovery::HASH_LEN);
    assert_eq!(hash.len(), base64url::encoded_len(recovery::HASH_LEN));
    // Small letters are the same code, so the same stored text.
    assert_eq!(recovery::seal(&CODE.to_ascii_lowercase(), &SALT).unwrap(), stored);
    // And the code verifies against it, in either case.
    assert_eq!(recovery::verify(CODE, &[stored.clone()]), Ok(Some(0)));
    assert_eq!(recovery::verify(&CODE.to_ascii_lowercase(), &[stored]), Ok(Some(0)));
}

#[test]
fn seal_refuses_anything_that_is_not_a_code() {
    // The vectors of RFC 4648 section 10, without padding, spell fewer bytes
    // than CODE_BYTES, so they are not codes here.
    for not_code in [
        "",
        "MY", "MZXQ", "MZXW6", "MZXW6YQ", "MZXW6YTB", "MZXW6YTBOI",
        // The whole 20-byte RFC 4226 secret: thirty-two characters.
        "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        "GEZDGNBVGY3TQOJ",   // fifteen characters
        "GEZDGNBVGY3TQOJQX", // seventeen characters
        "0EZDGNBVGY3TQOJQ", "1EZDGNBVGY3TQOJQ", "8EZDGNBVGY3TQOJQ", "9EZDGNBVGY3TQOJQ",
        "GEZDGNBVGY3TQOJQ=", "GEZDGNBVGY3TQOJQ ", " GEZDGNBVGY3TQOJQ", "GEZDGNBVGY3TQOJ-",
        "GEZDGNBVGY3TQOJ\u{e9}",
    ] {
        assert_eq!(recovery::seal(not_code, &SALT), Err(Refused::Code), "{not_code:?}");
    }
    assert!(recovery::seal(CODE, &SALT).is_ok());
    assert!(recovery::seal(&CODE.to_ascii_lowercase(), &SALT).is_ok());
}

// ---- generate ----

#[test]
fn generate_refuses_no_codes_and_more_than_the_limit() {
    for count in [0, recovery::MAX_CODES + 1, usize::MAX] {
        assert_eq!(recovery::generate(count).err(), Some(Refused::Count), "{count}");
    }
    assert!(recovery::generate(1).is_ok());
    assert!(recovery::generate(recovery::MAX_CODES).is_ok());
}

#[test]
fn generate_gives_codes_to_show_and_only_hashes_to_store() {
    let batch = recovery::generate(8).unwrap();
    assert_eq!((batch.codes.len(), batch.stored.len()), (8, 8));
    for (i, (code, stored)) in batch.codes.iter().zip(batch.stored.iter()).enumerate() {
        assert_eq!(code.len(), recovery::CODE_CHARS, "{code}");
        assert!(code.bytes().all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b)), "{code}");
        assert!(stored.starts_with("$recovery-sha256$"), "{stored}");
        // The stored text is exactly the one seal writes for the code and the
        // entry's salt.
        let salt = base64url::decode(stored.split('$').nth(2).unwrap()).unwrap();
        assert_eq!(recovery::seal(code, &salt.try_into().unwrap()).unwrap(), *stored);
        // And the code matches its own entry, and no other.
        assert_eq!(recovery::verify(code, &batch.stored), Ok(Some(i)), "{code}");
    }
    // The codes are distinct: a collision has chance about 8*7/2^81.
    let mut unique = batch.codes.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 8);
    // A code that was not made is not one of them.
    assert_eq!(recovery::verify(CODE, &batch.stored), Ok(None));
    // Each entry has a salt of its own.
    let mut salts: Vec<&str> = batch.stored.iter().map(|text| text.split('$').nth(2).unwrap()).collect();
    salts.sort();
    salts.dedup();
    assert_eq!(salts.len(), 8);
}

#[test]
fn the_salt_changes_the_stored_text_of_the_same_code() {
    let first = recovery::seal(CODE, &SALT).unwrap();
    let second = recovery::seal(CODE, &[8; recovery::SALT_BYTES]).unwrap();
    assert_ne!(first.rsplit('$').next(), second.rsplit('$').next());
    assert_eq!(recovery::verify(CODE, &[first, second]), Ok(Some(1)));
}

// ---- used once ----

#[test]
fn a_code_is_used_up_once_its_entry_is_gone() {
    let batch = recovery::generate(4).unwrap();
    let mut stored = batch.stored.clone();
    // The second code matches the second entry.
    let at = recovery::verify(&batch.codes[1], &stored).unwrap();
    assert_eq!(at, Some(1));
    // The caller uses it up in the same step that signs in.
    stored.remove(at.unwrap());
    // The same code matches nothing now, for good.
    assert_eq!(recovery::verify(&batch.codes[1], &stored), Ok(None));
    // The other codes still match their entries, at their new positions.
    assert_eq!(recovery::verify(&batch.codes[0], &stored), Ok(Some(0)));
    assert_eq!(recovery::verify(&batch.codes[2], &stored), Ok(Some(1)));
    assert_eq!(recovery::verify(&batch.codes[3], &stored), Ok(Some(2)));
}

#[test]
fn the_same_text_stored_twice_reports_its_last_position() {
    let text = recovery::seal(CODE, &SALT).unwrap();
    let stored = vec![text.clone(), text];
    assert_eq!(recovery::verify(CODE, &stored), Ok(Some(1)));
}

// ---- a broken store ----

#[test]
fn verify_refuses_a_stored_text_seal_did_not_write() {
    let good = recovery::seal(CODE, &SALT).unwrap();
    let bad = [
        "".to_string(),
        CODE.to_string(), // the code itself, not a hash
        "$recovery-sha256$".to_string(),
        text(recovery::SALT_BYTES - 1, recovery::HASH_LEN),
        text(recovery::SALT_BYTES + 1, recovery::HASH_LEN),
        text(recovery::SALT_BYTES, recovery::HASH_LEN - 1),
        text(recovery::SALT_BYTES, recovery::HASH_LEN + 1),
        format!("$recovery-sha256${}", base64url::encode(&[0u8; recovery::HASH_LEN])), // no salt
        format!("$recovery-sha256$={}", &text(recovery::SALT_BYTES, recovery::HASH_LEN)[17..]),
        format!("{}$", text(recovery::SALT_BYTES, recovery::HASH_LEN)),
    // A text another module writes.
        "$pbkdf2-sha256$i=10000$AAECAwQFBgcICQoLDA0ODw$5RUHDgNTp9sBOWGYS4e6u57cz_Sq3_TQgaDP_8MW6L8".to_string(),
    ];
    for text in &bad {
        assert_eq!(recovery::verify(CODE, &[text.clone()]), Err(Refused::Malformed), "{text}");
        // Even beside a good entry: the store is broken.
        assert_eq!(recovery::verify(CODE, &[good.clone(), text.clone()]), Err(Refused::Malformed), "{text}");
    }
    // A well-formed text that matches nothing is just no match, and an empty
    // store matches nothing.
    let zeros = text(recovery::SALT_BYTES, recovery::HASH_LEN);
    assert_eq!(recovery::verify(CODE, &[zeros]), Ok(None));
    assert_eq!(recovery::verify(CODE, &[]), Ok(None));
}

// ---- a wrong code ----

#[test]
fn a_code_that_is_not_a_code_is_just_wrong() {
    let stored = [recovery::seal(CODE, &SALT).unwrap()];
    for given in [
        "",
        "MY", "MZXW6YTBOI", // RFC 4648 section 10, without padding
        "GEZDGNBVGY3TQOJ", "GEZDGNBVGY3TQOJQX",
        "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        "0EZDGNBVGY3TQOJQ", "1EZDGNBVGY3TQOJQ", "8EZDGNBVGY3TQOJQ", "9EZDGNBVGY3TQOJQ",
        "GEZDGNBVGY3TQOJQ=", "GEZDGNBVGY3TQOJQ ", " GEZDGNBVGY3TQOJQ", "GEZDGNBVGY3TQOJ-",
        "GEZDGNBVGY3TQOJ\u{e9}", "gezdgnbvgy3tqojq ",
        "\u{660}\u{668}\u{661}\u{668}\u{660}\u{664}",
    ] {
        assert_eq!(recovery::verify(given, &stored), Ok(None), "{given:?}");
    }
    // A code of the right form that was never made is wrong too.
    assert_eq!(recovery::verify("AAAAAAAAAAAAAAAA", &stored), Ok(None));
}

#[test]
fn a_code_that_differs_in_any_character_is_refused() {
    let stored = [recovery::seal(CODE, &SALT).unwrap()];
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    for at in 0..recovery::CODE_CHARS {
        for &other in alphabet.iter() {
            if other == CODE.as_bytes()[at] {
                continue;
            }
            let mut bad = CODE.as_bytes().to_vec();
            bad[at] = other;
            let bad = String::from_utf8(bad).unwrap();
            assert_eq!(recovery::verify(&bad, &stored), Ok(None), "{bad} for {CODE}");
        }
    }
}
