//! SHA-1, because RFC 6455 asks for it, and for nothing else.
//!
//! The opening handshake hashes the client's key with SHA-1 (RFC 6455 section
//! 4.2.2). That proves only that the server read a WebSocket handshake and
//! did not echo some other HTTP exchange; it secures nothing, and the RFC
//! says so itself (section 10.8). SHA-1 is broken for collisions, so do not
//! use this function for a signature, a token, a password or anything else.
//! It is private to this crate for that reason.

/// The 20-byte SHA-1 digest of `data` (RFC 3174).
pub(crate) fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    // Padding: one 0x80 byte, zeros up to 8 short of a block, then the bit length.
    let used = data.len() % 64;
    let pad = if used < 56 { 56 - used } else { 120 - used };
    let mut message = data.to_vec();
    message.push(0x80);
    message.resize(data.len() + pad, 0);
    message.extend_from_slice(&(data.len() as u64).wrapping_mul(8).to_be_bytes());
    for block in message.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (i, word) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for t in 16..80 {
            w[t] = (w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (t, word) in w.iter().enumerate() {
            let (f, k) = match t / 20 {
                0 => ((b & c) | (!b & d), 0x5A82_7999),
                1 => (b ^ c ^ d, 0x6ED9_EBA1),
                2 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let next = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*word);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = next;
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}
