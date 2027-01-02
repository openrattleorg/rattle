# uuid

Universally Unique Identifiers (RFC 9562) in plain Rust: parse and format the canonical, braced and URN text forms, the nil and max UUIDs, version and variant, version 4 from the operating system's random source, version 5 from a namespace and a name, version 6 from a timestamp, clock sequence and node, version 7 from a Unix time and random bytes, with a generator that stays strictly increasing, and version 8 from bytes of your own layout.

| Item | What | Notes |
|---|---|---|
| `Uuid` | 128 bits, ordered as its bytes | `parse` reads the canonical 8-4-4-4-12 form in either case; `parse_any` also reads the braced and `urn:uuid:` forms; `Display` writes canonical lower case, `to_braced` and `to_urn` write the other forms in lower case. `from_bytes`, `as_bytes`, `into_bytes` move the raw bytes. `NIL` and `MAX` are the all-zero and all-one UUIDs |
| `Uuid::version` | The version number | The high 4 bits of octet 6, 0 to 15 |
| `Uuid::variant` | The variant | From the high bits of octet 8: `Ncs`, `Rfc9562`, `Microsoft`, `Future` |
| `Uuid::new_v4` | Version 4 (random) | From `crypto::random`, the OS source. An `Error` when there is none, never a predictable value. `new_v4_from_random` takes the bytes directly, for tests |
| `Uuid::new_v5` | Version 5 (name-based, SHA-1) | From a namespace UUID and the name's bytes; the same inputs always give the same UUID. `NAMESPACE_DNS`, `NAMESPACE_URL`, `NAMESPACE_OID` and `NAMESPACE_X500` are the RFC 9562 namespaces |
| `Uuid::new_v6` | Version 6 (time of version 1, sorts by time) | From a 60-bit timestamp (100 ns steps since 1582-10-15), a 14-bit clock sequence and a 6-byte node, all given by the caller; higher bits are dropped |
| `Uuid::new_v8` | Version 8 (your own layout) | From 16 bytes; only the four version bits and two variant bits are replaced |
| `Uuid::new_v7` | Version 7 (Unix time plus random) | From a Unix time in milliseconds (truncated to 48 bits) and 10 random bytes: `rand_a` (12 bits) and `rand_b` (62 bits), in the layout of RFC 9562 |
| `GeneratorV7` | A monotonic version 7 generator | Each call takes the current Unix time in milliseconds and returns a UUID strictly greater than every one before it: within one millisecond, and when the clock goes back |

## The text form

`parse` reads exactly the canonical 8-4-4-4-12 form, in either case: no braces, no `urn:uuid:` prefix, no missing or misplaced dashes, no non-hexadecimal character. `Display` writes lower case, so `parse(&u.to_string()) == u` always holds.

`parse_any` reads every form this crate supports: the canonical form, `{...}`, and `urn:uuid:...`. Hexadecimal digits are read in either case, and the `urn:uuid:` prefix is matched without regard to case, since a URI scheme and URN namespace are case-insensitive (RFC 8141). Braces must match exactly: a missing or extra brace, whitespace, or any other deviation returns `None`. `to_braced` and `to_urn` write lower case, and `parse_any` reads both back.

```rust
use uuid::Uuid;

let u = Uuid::parse("ABCDEF01-2345-6789-ABCD-EF0123456789").unwrap();
assert_eq!(u.to_string(), "abcdef01-2345-6789-abcd-ef0123456789");
assert_eq!(Uuid::parse_any("{ABCDEF01-2345-6789-ABCD-EF0123456789}"), Some(u));
assert_eq!(u.to_braced(), "{abcdef01-2345-6789-abcd-ef0123456789}");
assert_eq!(u.to_urn(), "urn:uuid:abcdef01-2345-6789-abcd-ef0123456789");
```

## Version 4

`new_v4` fills 16 bytes from the operating system's random source (`crypto::random`: `/dev/urandom` on Unix, `ProcessPrng` on Windows) and sets the version and variant bits. When no random bytes can be had (no source, or reading it failed), it returns `Error::NoRandom`: it never falls back to a clock, a counter or any predictable value, because a predictable UUID is worse than none.

## Version 7

`new_v7(unix_ts_ms, random)` writes the layout of RFC 9562: the low 48 bits of the Unix time in milliseconds in the first six octets, then the version, `rand_a` (12 bits), the variant, and `rand_b` (62 bits). The 10 random bytes provide 74 bits: `rand_a` takes the low 4 bits of `random[0]` and all of `random[1]`; `rand_b` takes the low 6 bits of `random[2]` and all of `random[3..10]`. The high bits of `random[0]` and `random[2]` are not used.

`GeneratorV7` wraps this with monotonicity. Each call takes the current Unix time in milliseconds (the caller reads the clock; the crate does not) and returns a UUID strictly greater than every one before it:

* a later time than the last one uses it with fresh random bytes;
* the same time, or an earlier one (the clock went back), keeps the last time and increments the 74 random bits, so the UUID still grows in byte order.

**These UUIDs can be guessed:** within one millisecond, or while the clock is behind, the next one is the last plus 1, so someone holding one can tell its neighbours. Use `new_v4` for anything that must be unguessable, such as a token.

The random bytes come from the OS through `crypto::random`; when none can be had, the call returns `Error::NoRandom` and the generator's state is left unchanged. If the generator ever produced 2^74 UUIDs in one millisecond, it returns `Error::Exhausted` rather than repeating a value.

## Ordering

The derived `Ord` compares the 16 bytes as a big-endian integer, which is byte order: `u1 < u2` exactly when `u1.as_bytes() < u2.as_bytes()`.

## What it does not do

- **Versions 1, 2 and 3.** Versions 4 to 8 are made here. Version 3 hashes a name with MD5; versions 1 and 2 are older time-based layouts, and version 6 holds the time of version 1. Version 5 takes a namespace UUID and the name's bytes and uses `crypto::sha1`.
- **Reading the clock.** A Unix time in milliseconds is always an argument. The caller decides where it comes from.
- **Other text forms.** The 32-digit simple form, Microsoft's mixed-endian GUID layout, base64 and other encodings are not read or written.

## Tests

`stack/test.sh uuid`. They check the nil and max UUIDs, both cases on input and lower case on output, round trips of sample byte patterns, the vectors of RFC 9562 appendix A, malformed text (wrong length, misplaced dashes, non-hexadecimal characters, braces and a URN prefix refused by the strict parser), the braced and URN forms read by `parse_any` and written by `to_braced` and `to_urn`, mixed case, missing and extra braces, malformed wrapped text, version and variant at every boundary of octet 8, versions 4, 6, 7 and 8 from known inputs against the RFC 9562 layout, the order of version 6 across its timestamp fields, byte-order comparison, and the monotonicity of `GeneratorV7` within one millisecond and when the clock goes back. The tests that need the OS random source run on Unix and Windows. The error paths (a random source that fails, an exhausted generator) are tested on every platform by passing a source to the private step of `new_v4` and `GeneratorV7::next`.
