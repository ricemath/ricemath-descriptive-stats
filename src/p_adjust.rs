//! Adjusted p-values for many tests, and the rejection set at a level `alpha`.
//!
//! Methods: Bonferroni, Sidak, Holm, Holm-Sidak, Hochberg, Benjamini-Hochberg and
//! Benjamini-Yekutieli. The functions do not allocate: the caller gives `out` (or `out_flags`)
//! and an index buffer `work` of at least `p.len()` elements.
//!
//! Arithmetic: the formulas are evaluated in `f64` through `libm` and rounded to the caller's
//! type once at the end, so results are the same bits on every platform.
//!
//! Units: a p-value and `alpha` are probabilities with no unit.
//!
//! Row: P-VALUE-ADJUSTMENTS-RS. Spec: none (the formulas are in the doc of each function).

use crate::error::{Error, check_len, invalid};
use crate::float::Float;

/// The multiple-testing correction of [`p_adjust`] and [`reject`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdjustMethod {
    /// Bonferroni: `min(1, m p_i)`; controls the family-wise error rate.
    Bonferroni,
    /// Sidak: `1 - (1 - p_i)^m`; exact for independent tests.
    Sidak,
    /// Holm step-down: controls the family-wise error rate.
    Holm,
    /// Holm with Sidak thresholds: controls the family-wise error rate for independent tests.
    HolmSidak,
    /// Hochberg step-up: needs independent tests or some positive dependence.
    Hochberg,
    /// Benjamini-Hochberg: controls the false discovery rate under independence or positive dependence.
    BenjaminiHochberg,
    /// Benjamini-Yekutieli: controls the false discovery rate under any dependence.
    BenjaminiYekutieli,
}

/// Checks the p-values: at least one value, each finite and in `[0, 1]`. A NaN is an error here,
/// before any sort.
fn check_p<T: Float>(p: &[T]) -> Result<(), Error> {
    if p.is_empty() {
        return Err(invalid("p", "has too few values"));
    }
    if p.iter()
        .all(|v| v.is_finite() && *v >= T::ZERO && *v <= T::ONE)
    {
        Ok(())
    } else {
        Err(invalid("p", "must be finite, at least 0 and at most 1"))
    }
}

/// Checks the level: finite and in `(0, 1)`.
fn check_alpha<T: Float>(alpha: T) -> Result<f64, Error> {
    if alpha.is_finite() && alpha > T::ZERO && alpha < T::ONE {
        Ok(alpha.to_f64())
    } else {
        Err(invalid("alpha", "must be above 0 and below 1"))
    }
}

/// The harmonic number `c(m) = sum_{i=1..m} 1/i` of [`AdjustMethod::BenjaminiYekutieli`].
fn harmonic(m: usize) -> f64 {
    let mut sum = 0.0_f64;
    let mut i = 1_usize;
    let mut x = 1.0_f64;
    while i <= m {
        sum += 1.0 / x;
        i += 1;
        x += 1.0;
    }
    sum
}

/// A count as `f64`, rounded once like an `as` cast (two exact 32-bit halves, one rounding).
fn count_f64(n: usize) -> f64 {
    let v = u64::try_from(n).unwrap_or(u64::MAX);
    let hi = u32::try_from(v >> 32).unwrap_or(u32::MAX);
    let lo = u32::try_from(v & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(hi) * 4_294_967_296.0 + f64::from(lo)
}

/// The p-value at `idx` as `f64`; `idx` is below `p.len()` by construction.
fn p_at<T: Float>(p: &[T], idx: usize) -> f64 {
    p.get(idx).map_or(0.0, |v| v.to_f64())
}

/// Stores `v` at `idx` when `idx` is in range (it is, by construction).
fn put<V>(out: &mut [V], idx: usize, v: V) {
    if let Some(s) = out.get_mut(idx) {
        *s = v;
    }
}

/// Fills `work[..m]` with the indices of `p` in ascending order. Ties keep their input order
/// (the order is total: the index breaks ties), so the sort is stable.
fn sort_indices<T: Float>(p: &[T], work: &mut [usize]) {
    let m = p.len();
    let Some(w) = work.get_mut(..m) else {
        return;
    };
    for (i, slot) in w.iter_mut().enumerate() {
        *slot = i;
    }
    w.sort_unstable_by(|&a, &b| match (p.get(a), p.get(b)) {
        (Some(x), Some(y)) => x.total_cmp(y).then(a.cmp(&b)),
        _ => a.cmp(&b),
    });
}

/// The unrounded adjusted value of sorted position `j` (1-based) for a step-up or step-down
/// method. `pv` is the p-value, `m` the number of tests.
fn raw_adjusted(method: AdjustMethod, m: f64, j: f64, pv: f64, c_m: f64) -> f64 {
    let capped = |v: f64| if v > 1.0 { 1.0 } else { v };
    match method {
        AdjustMethod::Bonferroni => capped(m * pv),
        AdjustMethod::Sidak => capped(-libm::expm1(m * libm::log1p(-pv))),
        AdjustMethod::Holm | AdjustMethod::Hochberg => capped((m - j + 1.0) * pv),
        AdjustMethod::HolmSidak => capped(-libm::expm1((m - j + 1.0) * libm::log1p(-pv))),
        AdjustMethod::BenjaminiHochberg => capped(m * pv / j),
        AdjustMethod::BenjaminiYekutieli => capped(m * c_m * pv / j),
    }
}

/// Writes the adjusted p-values, in the order of the input, to `out`. Use it when many tests
/// need a corrected p-value each.
///
/// Holm-type adjusted values are running maxima over the sorted p-values (step-down); Hochberg
/// and the Benjamini rules take running minima from the largest p-value (step-up). Each
/// adjusted value is cut at 1. Equal p-values get equal adjusted values.
///
/// The formulas are in the doc of [`AdjustMethod`] and of [`reject`]. The sort is stable and
/// uses `work`; the function does not allocate.
///
/// Number type: `p` and `out` have the caller's type `T`; the formulas run in `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"` for an empty slice or a value that is NaN, infinite or outside
/// `[0, 1]` (checked before the sort); `"out"` or `"work"` when the slice is shorter than
/// `p.len()`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{AdjustMethod, p_adjust};
/// let p = [0.01_f64, 0.04, 0.03, 0.005];
/// let (mut out, mut work) = ([0.0_f64; 4], [0_usize; 4]);
/// p_adjust(&p, AdjustMethod::Holm, &mut out, &mut work).unwrap();
/// assert!((out[0] - 0.03).abs() < 1e-12 && (out[3] - 0.02).abs() < 1e-12);
/// ```
///
/// # See also
/// [`reject`]; reading: [Holm-Bonferroni method](https://en.wikipedia.org/wiki/Holm%E2%80%93Bonferroni_method),
/// [False discovery rate](https://en.wikipedia.org/wiki/False_discovery_rate).
///
/// # References
///
/// Method: `docs/methods/p_adjust.md#p_adjust`.
pub fn p_adjust<T: Float>(
    p: &[T],
    method: AdjustMethod,
    out: &mut [T],
    work: &mut [usize],
) -> Result<(), Error> {
    check_p(p)?;
    let m = p.len();
    check_len("out", out.len(), m)?;
    check_len("work", work.len(), m)?;
    sort_indices(p, work);
    let order = work.get(..m).ok_or_else(|| invalid("work", "too short"))?;
    let mf = count_f64(m);
    let c_m = if matches!(method, AdjustMethod::BenjaminiYekutieli) {
        harmonic(m)
    } else {
        1.0
    };
    match method {
        AdjustMethod::Holm | AdjustMethod::HolmSidak => {
            let mut running = 0.0_f64;
            for (i, &idx) in order.iter().enumerate() {
                let raw = raw_adjusted(method, mf, count_f64(i + 1), p_at(p, idx), c_m);
                if raw > running {
                    running = raw;
                }
                put(out, idx, T::from_f64(running));
            }
        }
        AdjustMethod::Hochberg
        | AdjustMethod::BenjaminiHochberg
        | AdjustMethod::BenjaminiYekutieli => {
            let mut running = 1.0_f64;
            for (i, &idx) in order.iter().enumerate().rev() {
                let raw = raw_adjusted(method, mf, count_f64(i + 1), p_at(p, idx), c_m);
                if raw < running {
                    running = raw;
                }
                put(out, idx, T::from_f64(running));
            }
        }
        AdjustMethod::Bonferroni | AdjustMethod::Sidak => {
            for idx in 0..m {
                let raw = raw_adjusted(method, mf, 1.0, p_at(p, idx), c_m);
                put(out, idx, T::from_f64(raw));
            }
        }
    }
    Ok(())
}

/// Use it to decide which tests are rejected at level `alpha`. It applies the step rule of the
/// method and writes the rejections to `out_flags` (true for a rejected test, in the order of the
/// input). It returns the number of rejections and uses the p-values directly, not the adjusted ones.
///
/// Rules (`p_(1) <= ... <= p_(m)`, `k` is the sorted position, 1-based):
/// - Bonferroni: reject `p_(k) <= alpha / m`.
/// - Sidak: reject `p_(k) <= 1 - (1 - alpha)^(1/m)`.
/// - Holm (step-down): reject while `p_(k) <= alpha / (m + 1 - k)`; stop at the first failure.
/// - Holm-Sidak (step-down): reject while `p_(k) <= 1 - (1 - alpha)^(1/(m + 1 - k))`.
/// - Hochberg (step-up): reject `1..k` for the largest `k` with `p_(k) <= alpha / (m + 1 - k)`.
/// - Benjamini-Hochberg (step-up): the largest `k` with `p_(k) <= k alpha / m`.
/// - Benjamini-Yekutieli (step-up): the largest `k` with `p_(k) <= k alpha / (m c(m))`, where
///   `c(m) = sum_{i=1..m} 1/i`.
///
/// The step-up rules reject the sorted prefix `1..k`. Equal p-values are rejected together.
///
/// Number type: `p` has the caller's type `T`; the thresholds run in `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"p"` as in [`p_adjust`]; `"alpha"` when `alpha` is not finite or not
/// in `(0, 1)`; `"out_flags"` or `"work"` when the slice is shorter than `p.len()`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{AdjustMethod, reject};
/// let p = [0.01_f64, 0.04, 0.03, 0.005];
/// let (mut flags, mut work) = ([false; 4], [0_usize; 4]);
/// let count = reject(&p, 0.05, AdjustMethod::BenjaminiHochberg, &mut flags, &mut work).unwrap();
/// assert_eq!(count, 4);
/// assert!(reject(&p, 0.0, AdjustMethod::Holm, &mut flags, &mut work).is_err());
/// ```
///
/// # See also
/// [`p_adjust`]; reading: [False discovery rate](https://en.wikipedia.org/wiki/False_discovery_rate).
///
/// # References
///
/// Method: `docs/methods/p_adjust.md#reject`.
pub fn reject<T: Float>(
    p: &[T],
    alpha: T,
    method: AdjustMethod,
    out_flags: &mut [bool],
    work: &mut [usize],
) -> Result<usize, Error> {
    check_p(p)?;
    let a = check_alpha(alpha)?;
    let m = p.len();
    check_len("out_flags", out_flags.len(), m)?;
    check_len("work", work.len(), m)?;
    sort_indices(p, work);
    let order = work.get(..m).ok_or_else(|| invalid("work", "too short"))?;
    let mf = count_f64(m);
    let threshold = |k: usize| -> f64 {
        let kf = count_f64(k);
        match method {
            AdjustMethod::Bonferroni => a / mf,
            AdjustMethod::Sidak => -libm::expm1(libm::log1p(-a) / mf),
            AdjustMethod::HolmSidak => -libm::expm1(libm::log1p(-a) / (mf + 1.0 - kf)),
            AdjustMethod::Holm | AdjustMethod::Hochberg => a / (mf + 1.0 - kf),
            AdjustMethod::BenjaminiHochberg => kf * a / mf,
            AdjustMethod::BenjaminiYekutieli => kf * a / (mf * harmonic(m)),
        }
    };
    let step_down = matches!(method, AdjustMethod::Holm | AdjustMethod::HolmSidak);
    let mut count = 0_usize;
    for k in 1..=m {
        let idx = order.get(k - 1).copied().unwrap_or(0);
        if p_at(p, idx) <= threshold(k) {
            count = k;
        } else if step_down {
            break;
        }
    }
    for (r, &idx) in order.iter().enumerate() {
        put(out_flags, idx, r < count);
    }
    Ok(count)
}

#[rustfmt::skip]
#[path = "generated/p_adjust.rs"]
mod forms;
pub use forms::*;
