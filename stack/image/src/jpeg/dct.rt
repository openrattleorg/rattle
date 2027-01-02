//! The 8 × 8 discrete cosine transform, both ways, in integers the way
//! libjpeg's "islow" code does it (`jidctint.c` and `jfdctint.c`), so that a
//! picture read here comes out as libjpeg-turbo, and so Pillow and most
//! browsers, read it.
//!
//! Each transform runs along one direction, then the other, on numbers scaled
//! up by `2^CONST_BITS` for the cosines and by `2^PASS1_BITS` between the two
//! passes, and rounds the same way libjpeg does. The arithmetic is in `i64`,
//! so a damaged file with huge coefficients cannot overflow it.

/// The bits after the point in each fixed-point cosine.
const CONST_BITS: u32 = 13;
/// The bits of extra precision kept between the two passes.
const PASS1_BITS: u32 = 2;

// The cosines, as `FIX(x)` in libjpeg: `x × 2^13`, rounded.
const FIX_0_298631336: i64 = 2446;
const FIX_0_390180644: i64 = 3196;
const FIX_0_541196100: i64 = 4433;
const FIX_0_765366865: i64 = 6270;
const FIX_0_899976223: i64 = 7373;
const FIX_1_175875602: i64 = 9633;
const FIX_1_501321110: i64 = 12299;
const FIX_1_847759065: i64 = 15137;
const FIX_1_961570560: i64 = 16069;
const FIX_2_053119869: i64 = 16819;
const FIX_2_562915447: i64 = 20995;
const FIX_3_072711026: i64 = 25172;

/// `x / 2^n`, rounded half up.
fn descale(x: i64, n: u32) -> i64 {
    (x + (1 << (n - 1))) >> n
}

/// The odd part shared by both transforms: four inputs, each times a cosine,
/// summed in the four ways the butterfly needs.
fn odd_part(t0: i64, t1: i64, t2: i64, t3: i64) -> [i64; 4] {
    let z1 = t0 + t3;
    let z2 = t1 + t2;
    let z3 = t0 + t2;
    let z4 = t1 + t3;
    let z5 = (z3 + z4) * FIX_1_175875602;
    let t0 = t0 * FIX_0_298631336;
    let t1 = t1 * FIX_2_053119869;
    let t2 = t2 * FIX_3_072711026;
    let t3 = t3 * FIX_1_501321110;
    let z1 = z1 * -FIX_0_899976223;
    let z2 = z2 * -FIX_2_562915447;
    let z3 = z3 * -FIX_1_961570560 + z5;
    let z4 = z4 * -FIX_0_390180644 + z5;
    [t0 + z1 + z3, t1 + z2 + z4, t2 + z2 + z3, t3 + z1 + z4]
}

/// One inverse transform of eight values `v` (in natural order), each output
/// still scaled up by `2^CONST_BITS`.
fn inverse_1d(v: [i64; 8]) -> [i64; 8] {
    let z1 = (v[2] + v[6]) * FIX_0_541196100;
    let tmp2 = z1 + v[6] * -FIX_1_847759065;
    let tmp3 = z1 + v[2] * FIX_0_765366865;
    let tmp0 = (v[0] + v[4]) << CONST_BITS;
    let tmp1 = (v[0] - v[4]) << CONST_BITS;
    let (e10, e13, e11, e12) = (tmp0 + tmp3, tmp0 - tmp3, tmp1 + tmp2, tmp1 - tmp2);
    let [o0, o1, o2, o3] = odd_part(v[7], v[5], v[3], v[1]);
    [e10 + o3, e11 + o2, e12 + o1, e13 + o0, e13 - o0, e12 - o1, e11 - o2, e10 - o3]
}

/// The 64 samples of a block from its quantised coefficients (natural
/// order) and the table they were quantised with, written to `out` row by
/// row, `stride` bytes apart. Results outside 0..=255 are clamped.
pub(super) fn inverse(coefs: &[i16; 64], quant: &[u16; 64], out: &mut [u8], stride: usize) {
    let mut work = [0i64; 64];
    for col in 0..8 {
        let v: [i64; 8] = std::array::from_fn(|row| coefs[row * 8 + col] as i64 * quant[row * 8 + col] as i64);
        if v[1..].iter().all(|&x| x == 0) {
            // Only the average: the whole column is that value (exactly what
            // the full transform gives, but faster).
            for row in 0..8 {
                work[row * 8 + col] = v[0] << PASS1_BITS;
            }
            continue;
        }
        let r = inverse_1d(v);
        for row in 0..8 {
            work[row * 8 + col] = descale(r[row], CONST_BITS - PASS1_BITS);
        }
    }
    for row in 0..8 {
        let v: [i64; 8] = std::array::from_fn(|col| work[row * 8 + col]);
        let line = &mut out[row * stride..row * stride + 8];
        if v[1..].iter().all(|&x| x == 0) {
            line.fill(sample(descale(v[0], PASS1_BITS + 3)));
            continue;
        }
        let r = inverse_1d(v);
        for (slot, value) in line.iter_mut().zip(r) {
            *slot = sample(descale(value, CONST_BITS + PASS1_BITS + 3));
        }
    }
}

/// A centred sample (-128..=127 when in range) as the byte 0..=255.
fn sample(x: i64) -> u8 {
    (x + 128).clamp(0, 255) as u8
}

/// The forward transform of the 64 samples of a block (each minus 128),
/// scaled up by 8 as libjpeg leaves it, then divided by the quantisation
/// table (natural order) with rounding to the nearest. The result is in
/// natural order.
pub(super) fn forward(samples: &[i32; 64], quant: &[u16; 64]) -> [i16; 64] {
    let mut work = [0i64; 64];
    for row in 0..8 {
        let d: [i64; 8] = std::array::from_fn(|col| samples[row * 8 + col] as i64);
        let r = forward_1d(d, CONST_BITS - PASS1_BITS, |x| x << PASS1_BITS);
        work[row * 8..row * 8 + 8].copy_from_slice(&r);
    }
    let mut out = [0i16; 64];
    for col in 0..8 {
        let d: [i64; 8] = std::array::from_fn(|row| work[row * 8 + col]);
        let r = forward_1d(d, CONST_BITS + PASS1_BITS, |x| descale(x, PASS1_BITS));
        for row in 0..8 {
            out[row * 8 + col] = quantise(r[row], quant[row * 8 + col]);
        }
    }
    out
}

/// One forward transform of eight values: the cosine terms are descaled by
/// `shift` bits, and the two terms without a cosine are passed to `plain`.
fn forward_1d(d: [i64; 8], shift: u32, plain: impl Fn(i64) -> i64) -> [i64; 8] {
    let (tmp0, tmp7) = (d[0] + d[7], d[0] - d[7]);
    let (tmp1, tmp6) = (d[1] + d[6], d[1] - d[6]);
    let (tmp2, tmp5) = (d[2] + d[5], d[2] - d[5]);
    let (tmp3, tmp4) = (d[3] + d[4], d[3] - d[4]);
    let (tmp10, tmp13) = (tmp0 + tmp3, tmp0 - tmp3);
    let (tmp11, tmp12) = (tmp1 + tmp2, tmp1 - tmp2);
    let z1 = (tmp12 + tmp13) * FIX_0_541196100;
    let [o4, o5, o6, o7] = odd_part(tmp4, tmp5, tmp6, tmp7);
    [
        plain(tmp10 + tmp11),
        descale(o7, shift),
        descale(z1 + tmp13 * FIX_0_765366865, shift),
        descale(o6, shift),
        plain(tmp10 - tmp11),
        descale(o5, shift),
        descale(z1 + tmp12 * -FIX_1_847759065, shift),
        descale(o4, shift),
    ]
}

/// A coefficient scaled up by 8 divided by its table entry, rounded to the
/// nearest with halves away from zero, as libjpeg's `quantize` does.
fn quantise(x: i64, q: u16) -> i16 {
    // In 32 bits, which any 64 samples from -128 to 127 leave far from full: a processor divides these much faster.
    let divisor = (q as u32) << 3;
    let magnitude = ((x.unsigned_abs() as u32 + (divisor >> 1)) / divisor) as i16;
    if x < 0 { -magnitude } else { magnitude }
}
