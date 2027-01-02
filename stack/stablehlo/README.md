# stablehlo

Zero-dependency StableHLO v1.0 intermediate representation, static shape/type
verifier, MLIR text emitter, CPU reference evaluator, and order-independent
floating-point error bounds, following
[`rfcs/0149-ml-accelerators.md`](../../rfcs/0149-ml-accelerators.md).

## Modules

| Module | What |
|---|---|
| `ir` | `ElemType`, `TensorType` (capped at `MAX_RANK = 64` and `MAX_ELEMENTS = 1 << 24`), `Op`, `Module`, `Builder`, and `validate_module` for the full starting op set (elementwise, shape, `dot_general`, `reduce`, `convert`, `compare`, `select`, `constant`). |
| `emit` | `emit_module`: emits validated StableHLO v1.0 MLIR assembly text with explicit `precision = [...]` on `dot_general`. |
| `eval` | `eval_module`: `f64`/`i64` host evaluator for every op in the subset (see limitations below). |
| `bounds` | Order-independent error bounds (`unit_roundoff`, `underflow_unit`, `gamma`, `dot_error_bound`, `dot_error_bound_with_underflow`, `within_bound`). |

## Scope and limitations

- Runs on CPU with `rustc` alone (no Cargo or external dependencies).
- **`eval_module` computes in `f64` / `i64` only**: it does not round intermediate
  or output values to `f32`, `f16`, `bf16`, or `i32` (for example, `i32`
  overflow stays in `i64`). It implements IEEE `maximum`/`minimum` on signed
  zeros (`maximum(-0.0, 0.0) == +0.0`) and `TOTALORDER` comparisons via
  `f64::total_cmp`.
- **`emit_module` refuses `NaN` and infinite constant float literals** in text
  output.
- **Underflow and TPU precision**: `dot_error_bound` assumes no underflow; use
  `dot_error_bound_with_underflow` when operands or products may underflow
  (`gamma_n * sum_abs_products + 2 * n * eta`). Also, `precision = DEFAULT` on
  a TPU may round `f32` inputs to `bf16`, which invalidates `u = 2^-24`.
- The emitted text has not been compiled by XLA in this repository, and nothing here has run on a TPU or on
  AWS Trainium.
- Nothing here is proved (level A1 at best, once connected to a compiler
  backend and formal model).

## Tests

```sh
stack/test.sh stablehlo
```

On Windows:

```powershell
powershell -ExecutionPolicy Bypass -File stack\test.ps1 stablehlo
```
