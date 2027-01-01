# half

`F16` stores IEEE binary16 (5 exponent bits, 10 fraction bits). `Bf16` stores bfloat16 (8 and 7). Add `"//library/half"` to your Bazel target's `deps`. These are storage types: convert to `f32` to do arithmetic.

```rattle
use half::{Bf16, F16};

let sample = F16::from_bits(0x3e00);
assert_eq!(sample.to_f32(), 1.5f32);
assert_eq!(Bf16::from_f32(sample.to_f32()).to_bits(), 0x3fc0);
```

`from_bits` and `to_bits` use a `u16`, not a byte order. Widening to `f32` is exact. Narrowing rounds to nearest with ties to even, including the transition from subnormal to normal and the carry into infinity. The sign survives underflow to zero.

A NaN keeps its sign, its quiet or signaling bit and as much of its high payload as fits. Widening fills the low bits with zeros. If truncation would leave a zero fraction, narrowing sets the low bit to keep the result a NaN. This policy applies to the conversions, not to subsequent floating-point arithmetic.

From `rattle/`, `bazel build //library/half` checks the bit-level contracts. `bazel test //library/half/tests/conversions:all` checks the compiled conversions against a separate reference that counts in exact `f64` steps. It visits every encoding and the `f32` values at and immediately around each rounding boundary.
