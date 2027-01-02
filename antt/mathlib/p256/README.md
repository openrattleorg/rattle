# P-256: the mathematics behind `stack/crypto`

Proofs about the curve P-256 on top of this Mathlib. They show that the polynomials in
[`Formulas.antt`](src/Formulas.antt), the complete formulas of Renes, Costello and Batina for a = -3, are the group law
that Mathlib has for this curve. [`stack/crypto`](https://github.com/openrattleorg/stack/blob/main/crypto/README.md) adds and doubles points by those
formulas. That its code returns these polynomials is not proved here. Nothing in `stack/crypto` imports these proofs.

The two theorems are `sum` and `double` in [`P256.antt`](src/P256.antt). `Stands b X Y Z P` says that (X : Y : Z) are
homogeneous coordinates of the point `P`. If the arguments of the formulas stand for `P` and `Q`, what they return
stands for `P + Q`, in the group of Mathlib's `WeierstrassCurve.Affine.Point`. That holds for all points, also for
equal ones, opposite ones and the point at infinity.

| File | What it proves |
|---|---|
| [`Primes.antt`](src/Primes.antt) | the Lucas test, with powers computed on native numbers: `lucas` turns a certificate into `Nat.Prime p` |
| [`Modulus.antt`](src/Modulus.antt) | `modulus-is_prime`: the modulus of P-256, 2²⁵⁶ - 2²²⁴ + 2¹⁹² + 2⁹⁶ - 1, is a prime |
| [`NoRoot.antt`](src/NoRoot.antt) | `no_root`: x³ - 3x + b has no root modulo that prime, so no point of the curve has order 2 |
| [`Formulas.antt`](src/Formulas.antt) | the complete formulas of Renes, Costello and Batina for a = -3, and equations about them in any commutative ring |
| [`GroupLaw.antt`](src/GroupLaw.antt) | the group law over any field where the cubic has no root and 2 isn't 0; `one_point`: coordinates stand for one point only |
| [`P256.antt`](src/P256.antt) | the same for P-256: `sum` and `double` |

Check them from this folder:

```
antt check src
```

With nothing in the cache this also checks the part of Mathlib that they import, some 2,860 modules. With Preview 4's
`antt` and 12 threads on x86-64 Linux, that took 118 s and 3.4 GB of memory (`--no-cache`), and a second run 12 s and
1 GB, with other work on the machine. `../tools/run.sh library - WORK` checks the library, its examples and these
proofs, and writes to the folder `WORK`.

**Axioms.** The proofs rest on `lem`, excluded middle, and on `eps`, the choice function of this library. Both come in
through Mathlib; [`TRUST.md`](../TRUST.md) says what they mean.
