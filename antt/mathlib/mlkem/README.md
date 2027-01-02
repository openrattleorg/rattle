# ML-KEM: what the transform computes, and when decryption gives the message back

FIPS 203 multiplies the polynomials of ML-KEM by three programs: algorithm 9 transforms both, algorithm 11 multiplies the
results pair by pair, and algorithm 10 transforms back. Its section 4.3 says what they compute. These proofs, on top of
this Mathlib, show it of the loops.

On top of that stands a second result: for which noise the arithmetic of algorithms 13 to 15 gives the message back.

**They are about the algorithms, and not about a program that carries them out**: this repository has none yet. They don't
cover sampling, hashing, the encoding as bytes, the transform of Fujisaki and Okamoto, or how long anything takes, and
they say nothing of security.

## The transform

The theorems are in [`Product.antt`](src/Product.antt). `f` and `g` are arrays of integers modulo 3329, `polynomial f` is
the polynomial with `f`'s first 256 places as its coefficients, and `gamma k` is 17 ^ (2 BitRev₇(k) + 1).

- `the_transform_takes_remainders`: for each `k` below 128, the places `2k` and `2k + 1` of `ntt f` are the coefficients
  of the remainder of `polynomial f` modulo X² - `gamma k`: this divides the difference. So the order of the pairs is that
  of FIPS 203.
- `the_loops_multiply`: what comes back from algorithms 9, 11 and 10 is the product of `polynomial f` and `polynomial g`
  in the ring of ML-KEM, Mathlib's `AdjoinRoot (X ^ 256 + 1)`.

To trust them, read those two statements and [`Fips203.antt`](src/Fips203.antt) beside the standard.

## Decryption

ML-KEM doesn't always give the message back: with a very small probability, the noise is too large. So
`the_message_comes_back`, in [`Decryption.antt`](src/Decryption.antt), says for which noise it does: if each of its 256
coefficients is between -832 and 831, each bit of the message comes back. The bound is exact: with 832, a bit that is 1
comes back as 0 (`one_more_is_too_much`). **How likely such noise is, these proofs don't say.**

The noise is defined in [`Encryption.antt`](src/Encryption.antt), as an element of the ring:

    e · y + e₂ + (v' - v) - s · (e₁ + (u' - u))

Here `u` and `v` are what was sent, and `u'` and `v'` what was received, whatever that is. Compress and Decompress are in
this difference, so the theorem doesn't need to speak of them. `the_noise_is_an_array` shows that it always is an array of
256 coefficients, and `only_one`, that it is only one. The matrix, the secrets and the number of rows `k` are arbitrary.

| File | What is in it |
|---|---|
| [`Fips203.antt`](src/Fips203.antt) | algorithms 9 to 12, loop by loop, over any commutative ring. An array is a function of the index |
| [`Transform.antt`](src/Transform.antt) | the two theorems for a transform that halves and halves again, over any commutative ring, for constants that fit. Each step gives the quotient, so there is no Chinese remainder theorem and no root of unity in it |
| [`Loops.antt`](src/Loops.antt) | the loops do to an array what that transform does |
| [`Tables.antt`](src/Tables.antt) | the powers of 17 modulo 3329 fit, and 3303 is the inverse of 128 |
| [`Product.antt`](src/Product.antt) | the two theorems about the transform |
| [`Inverse.antt`](src/Inverse.antt) | the transform and the way back undo each other, up to the factor 128 |
| [`Hats.antt`](src/Hats.antt) | what an array after the transform stands for in the ring, also if no transform made it, as the matrix of FIPS 203 |
| [`Encryption.antt`](src/Encryption.antt) | the arithmetic of algorithms 13 to 15, and that the receiver has the message plus the noise |
| [`Decryption.antt`](src/Decryption.antt) | from the ring to each coefficient, and from a coefficient to its bit |
| [`Checks.antt`](src/Checks.antt) | the two tables of FIPS 203, appendix A, are these powers, by computing them |

Check them from this folder:

```
antt check src
```

With nothing in the cache this also checks the part of Mathlib that they import, some 2,860 modules. With Preview 4's
`antt` and 12 threads on x86-64 Linux, that took 141 s (`--no-cache`).
`../tools/run.sh library - WORK` checks the library, its examples and these proofs, and writes to the folder `WORK`.

**Axioms.** The proofs rest on `lem`, excluded middle, and on `eps`, the choice function of this library. Both come in
through Mathlib; [`TRUST.md`](../TRUST.md) says what they mean.

**Related work.** [rattle-mlkem](https://github.com/mikekelly/rattle-mlkem) proves ML-KEM code in Rattle against a
transcription of FIPS 203, in which these algorithms stand as the standard writes them. Outside Rattle,
[Formally verifying Kyber](https://eprint.iacr.org/2024/843) proves in EasyCrypt that ML-KEM is correct and secure, with
two implementations.
