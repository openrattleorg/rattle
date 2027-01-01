// SPDX-License-Identifier: Apache-2.0

use crate::ir::ElemType;

/// IEEE-754 unit roundoff `u` for floating-point element types (`rfcs/0149-ml-accelerators.md`).
pub fn unit_roundoff(elem: ElemType) -> Option<f64> {
    match elem {
        ElemType::F64 => Some(2.0_f64.powi(-53)),
        ElemType::F32 => Some(2.0_f64.powi(-24)),
        ElemType::F16 => Some(2.0_f64.powi(-11)),
        ElemType::BF16 => Some(2.0_f64.powi(-8)),
        ElemType::I32 | ElemType::I64 | ElemType::I1 => None,
    }
}

/// Half of the smallest positive subnormal `eta` for floating-point element types
/// (for `F64`, uses the smallest positive subnormal `2^-1074` as a sound upper bound
/// representable in `f64`).
pub fn underflow_unit(elem: ElemType) -> Option<f64> {
    match elem {
        ElemType::F64 => Some(f64::from_bits(1)),
        ElemType::F32 => Some(2.0_f64.powi(-150)),
        ElemType::F16 => Some(2.0_f64.powi(-25)),
        ElemType::BF16 => Some(2.0_f64.powi(-134)),
        ElemType::I32 | ElemType::I64 | ElemType::I1 => None,
    }
}

/// Order-independent summation bound factor `gamma_n = (n * u) / (1 - n * u)`.
///
/// Returns `None` when `u` is invalid or `n * u >= 1.0`.
pub fn gamma(n: usize, u: f64) -> Option<f64> {
    if !u.is_finite() || u < 0.0 {
        return None;
    }
    let nu = (n as f64) * u;
    if !nu.is_finite() || nu >= 1.0 {
        return None;
    }
    Some(nu / (1.0 - nu))
}

/// Worst-case error bound for a reduction or `dot_general` of `n` terms regardless of summation order.
///
/// Assumes no subnormal/underflow rounding occurs; use `dot_error_bound_with_underflow`
/// when inputs or partial products may underflow. Note also that `precision = DEFAULT`
/// on TPUs may round `f32` inputs to `bf16`, invalidating `u = 2^-24`.
pub fn dot_error_bound(n: usize, u: f64, sum_abs_products: f64) -> Option<f64> {
    if !sum_abs_products.is_finite() || sum_abs_products < 0.0 {
        return None;
    }
    let g = gamma(n, u)?;
    Some(g * sum_abs_products)
}

/// Order-independent error bound including an absolute subnormal/underflow term:
/// `gamma_n * sum_abs_products + 2 * n * eta`.
pub fn dot_error_bound_with_underflow(
    n: usize,
    elem: ElemType,
    sum_abs_products: f64,
) -> Option<f64> {
    let u = unit_roundoff(elem)?;
    let eta = underflow_unit(elem)?;
    let base = dot_error_bound(n, u, sum_abs_products)?;
    let bound = base + (2.0 * (n as f64)) * eta;
    bound.is_finite().then_some(bound)
}

/// Returns `true` iff `|actual - exact| <= bound` for finite values.
pub fn within_bound(actual: f64, exact: f64, bound: f64) -> bool {
    actual.is_finite()
        && exact.is_finite()
        && bound.is_finite()
        && bound >= 0.0
        && (actual - exact).abs() <= bound
}
