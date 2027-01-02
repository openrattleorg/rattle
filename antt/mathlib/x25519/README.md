# X25519: what the ladder computes

RFC 7748 defines the function X25519 by a program, the Montgomery ladder, and
[`stack/crypto/x25519`](https://github.com/openrattleorg/stack/blob/main/crypto/x25519/specs/Lib.antt) follows it: its contracts say that the code computes
that function. These proofs, on top of this Mathlib, say what the function means: it multiplies a point of the curve by a
number. Nothing in `stack/crypto` imports them.

The theorems are in [`X25519.antt`](src/X25519.antt). `k` and `u` are lists of bytes, `k` has 32, and `x_of d D` is the
affine x-coordinate of the point `D`, or 0 if `D` is the point at infinity.

- `on_curve25519`: if `u` stands for the x-coordinate of a point `D` of y² = x³ + 486662x² + x, then `x25519 k u` is the
  encoding of the x-coordinate of `decodeScalar25519 k • D`.
- `on_twist`: the same for a point of the quadratic twist, 2y² = x³ + 486662x² + x.
- `every_u`: every number modulo 2²⁵⁵ - 19 is the x-coordinate of a point of one or the other. So the two theorems cover
  every `u` that RFC 7748 accepts, also 0.

`•` is that of the commutative group on Mathlib's `WeierstrassCurve.Affine.Point`. `x25519` and the two decoders are
those of `stack/crypto/x25519/specs`, which `rfc7748/src` links to.

| File | What it proves |
|---|---|
| [`Field.antt`](src/Field.antt) | 2²⁵⁵ - 19 is a prime, by the Lucas test of [`p256`](../p256/README.md); 2 and 486662² - 4 are no squares modulo it |
| [`XOnly.antt`](src/XOnly.antt) | doubling, and adding two points of known difference, with x-coordinates alone, on the curve and its twists, over a field where 2 ≠ 0, d ≠ 0 and x² + Axz + z² is 0 only if z is |
| [`Numbers.antt`](src/Numbers.antt) | one turn of the ladder in RFC 7748 computes those polynomials |
| [`Ladder.antt`](src/Ladder.antt) | the whole ladder, by induction on the bits of the number |
| [`Scalar.antt`](src/Scalar.antt) | `decodeScalar25519` gives a number below 2²⁵⁵, so the ladder sees all its bits |
| [`X25519.antt`](src/X25519.antt) | the three theorems |

Check them from this folder:

```
antt check src
```

With nothing in the cache this also checks the part of Mathlib that they import, some 2,870 modules. With Preview 4's
`antt` and 12 threads on x86-64 Linux, that took 139 s and 3.4 GB of memory (`--no-cache`).
`../tools/run.sh library - WORK` checks the library, its examples and these proofs, and writes to the folder `WORK`.

**Axioms.** The proofs rest on `lem`, excluded middle, and on `eps`, the choice function of this library. Both come in
through Mathlib; [`TRUST.md`](../TRUST.md) says what they mean.
