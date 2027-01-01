//! Correlation coefficients: Pearson's r, Spearman's rho and Kendall's tau-b.
//! Pearson and Spearman tests use Student-t tails (regularized incomplete beta).
//!
//! Row `CORRELATION`. Tests: `tests/correlation.rs`. Spec: `spec/correlation.yaml`.
//!
//! Functions to write (keep each signature exactly):
//!
//! ```text
//! pub fn pearson<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
//! pub fn spearman<T: Float>(x: &[T], y: &[T], scratch: &mut [T]) -> Result<T, Error>
//! pub fn kendall_tau_b<T: Float>(x: &[T], y: &[T]) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names (the two slices of the row; give `spearman` a scratch of `3 n`).
//!
//! Inputs, in this order: `crate::error::check_data("x", x, 2)`; `y.len() == x.len()`, else
//! `InvalidInput "y"`; `check_data("y", y, 2)`; `spearman`:
//! `crate::error::check_len("scratch", scratch.len(), 3 n)`; `kendall_tau_b`: the pair count
//! `n (n - 1) / 2` exact (`crate::support::count_of`), else `InvalidInput "x"`.
//!
//! Method:
//! - `pearson`: the corrected two-pass means (as `crate::moments`; sums through
//!   `crate::support::Sum`), `sxy = sum dx dy`, `sxx = sum dx^2`, `syy = sum dy^2`;
//!   `sxx = 0` or `syy = 0`: `NoValue`. `r = sxy / (sqrt(sxx) sqrt(syy))` (no product
//!   `sxx syy`, which can overflow), clamped to `[-1, 1]`.
//! - `spearman`: Pearson's r of the tie-averaged ranks. Sorted copy of `x` in
//!   `scratch[..n]`, its ranks (`crate::support::sorted_rank`) into `scratch[n..2 n]`; the
//!   same for `y` into `scratch[2 n..3 n]` (reuse `scratch[..n]` for the sorted copy); then
//!   the Pearson sums of the two rank slices.
//! - `kendall_tau_b`: over all pairs `i < j` (`O(n^2)`, no scratch; a merge-sort form is 0.2
//!   work): `nc` (concordant), `nd` (discordant), `n1` pairs tied in `x`, `n2` pairs tied in
//!   `y`, `n0 = n (n - 1) / 2`; `tau_b = (nc - nd) / sqrt((n0 - n1) (n0 - n2))`, with the two
//!   factors as separate square roots; a zero factor: `NoValue`. Counts as floats.
//! - Results through `crate::error::value`.
//!
//! The `x` column: scipy `pearsonr`, `spearmanr`, `kendalltau` (`variant='b'`).

use crate::error::{Error, check_data, check_len, invalid, no_value, value};
use crate::float::Float;
use crate::support::{Sum, count_of, sorted_rank};
use crate::types::{Alternative, TestResult};

/// Returns straight-line correlation and a probability under the no-correlation assumption. Use it to assess evidence for linear association.
/// Pearson's coefficient and its Student-t p-value with `n - 2` degrees of freedom.
/// Requires equal lengths and at least three finite values per input.
/// `Greater` tests positive association; `Less` tests negative association.
/// Does not sort or modify either input and requires no scratch storage.
/// Number type: the coefficient is computed in the caller's type `T`; the p-value
/// is computed in `f64` and rounded once to `T`.
/// # Errors
/// Returns `InvalidInput` for invalid `x`, then `y`, and `NoValue` as in [`pearson`].
/// # Example
/// ```
/// use ricemath_descriptive_stats::{Alternative, correlation::pearson_test};
/// let result = pearson_test(&[1.0_f64, 2.0, 3.0], &[1.0, 2.0, 3.0], Alternative::Greater)?;
/// assert_eq!(result.p_value, 0.0);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`crate::pearson()`]; reading: [Pearson correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/correlation.md#pearson_test`.
pub fn pearson_test<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
) -> Result<TestResult<T>, Error> {
    let n = check_data("x", x, 3)?;
    correlation_test(pearson(x, y)?, n, alternative)
}

/// Returns rank correlation and an approximate probability under the no-association assumption. Use it to assess evidence for ordered association.
/// Spearman's coefficient and its asymptotic Student-t p-value with `n - 2` degrees of freedom.
/// Uses tie-averaged ranks, equal lengths, and at least three finite values per input.
/// Requires `3 * x.len()` scratch elements, as in [`spearman`]; inputs remain unchanged.
/// `Greater` tests positive association; `Less` tests negative association.
/// Number type: the coefficient is computed in the caller's type `T`; the p-value
/// is computed in `f64` and rounded once to `T`.
/// # Errors
/// Returns `InvalidInput` for invalid `x`, then `y`, then short `scratch`;
/// returns `NoValue` as in [`spearman`].
/// # Example
/// ```
/// use ricemath_descriptive_stats::{Alternative, correlation::spearman_test};
/// let result = spearman_test(&[1.0_f32, 2.0, 3.0], &[3.0, 2.0, 1.0],
///     Alternative::Less, &mut [0.0; 9])?;
/// assert_eq!(result.p_value, 0.0);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`crate::spearman()`]; reading: [Spearman's rank correlation coefficient](https://en.wikipedia.org/wiki/Spearman%27s_rank_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/correlation.md#spearman_test`.
pub fn spearman_test<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error> {
    let n = check_data("x", x, 3)?;
    correlation_test(spearman(x, y, scratch)?, n, alternative)
}

fn correlation_test<T: Float>(
    r: T,
    n: T,
    alternative: Alternative,
) -> Result<TestResult<T>, Error> {
    // Evaluate the beta tail in f64 also for f32, avoiding log-gamma cancellation there.
    let (r64, a) = (r.to_f64(), (n.to_f64() - 2.0) * 0.5);
    let w = (1.0 - r64) * (1.0 + r64);
    let two = if w == 0.0 {
        0.0
    } else if r64 == 0.0 {
        1.0
    } else if w > a / (a + 0.5) {
        // r² preserves the complementary argument even when w rounds to one.
        1.0 - beta_lower(0.5, a, r64 * r64)?
    } else {
        beta_lower(a, 0.5, w)?
    };
    let small = two * 0.5;
    let p = match alternative {
        Alternative::TwoSided => two,
        Alternative::Greater if r64 < 0.0 => 1.0 - small,
        Alternative::Less if r64 > 0.0 => 1.0 - small,
        Alternative::Greater | Alternative::Less => small,
    };
    Ok(TestResult {
        statistic: r,
        p_value: value(T::from_f64(p.clamp(0.0, 1.0)))?,
    })
}

pub(crate) fn beta_lower(a: f64, b: f64, x: f64) -> Result<f64, Error> {
    // Modified Lentz evaluation: alternating even/odd partial numerators of the
    // incomplete-beta fraction, with tiny denominators kept away from zero.
    let tiny = f64::MIN_POSITIVE / f64::EPSILON;
    let protect = |v: f64| {
        if v.abs() < tiny {
            if v < 0.0 { -tiny } else { tiny }
        } else {
            v
        }
    };
    let (mut c, mut d) = (1.0, 1.0 / protect(1.0 - (a + b) * x / (a + 1.0)));
    let mut h = d;
    for m in 1..=10000 {
        let m = f64::from(m);
        let twice = 2.0 * m;
        let even = m * (b - m) * x / ((a + twice - 1.0) * (a + twice));
        let odd = -(a + m) * (a + b + m) * x / ((a + twice) * (a + twice + 1.0));
        for numerator in [even, odd] {
            d = 1.0 / protect(1.0 + numerator * d);
            c = protect(1.0 + numerator / c);
            h *= d * c;
        }
        if (d * c - 1.0).abs() <= 4.0 * f64::EPSILON {
            let log = Float::ln_gamma(a + b) - Float::ln_gamma(a) - Float::ln_gamma(b)
                + a * Float::ln(x)
                + b * Float::ln(1.0 - x);
            return value(Float::exp(log) * h / a);
        }
    }
    Err(no_value("incomplete beta did not converge"))
}

/// Measures the strength and direction of a straight-line relationship. Use it for paired numerical measurements.
/// Pearson's `r = sum(dx dy) / (sqrt(sum(dx²)) sqrt(sum(dy²)))`,
/// using corrected two-pass means and clamping to `[-1, 1]`.
/// Requires at least two finite values in each slice, equal lengths and exact counts.
/// Does not sort the inputs or require scratch storage.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid `x`, then invalid `y`; `NoValue` for
/// zero variance or a nonfinite result.
/// # Example
/// ```
/// let r = ricemath_descriptive_stats::correlation::pearson(&[1.0_f64, 2.0], &[3.0, 5.0])?;
/// assert!((r - 1.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`crate::pearson_test()`]; reading: [Pearson correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/correlation.md#pearson`.
pub fn pearson<T: Float>(x: &[T], y: &[T]) -> Result<T, Error> {
    let n = check_pair(x, y)?;
    let mx = center(x, n);
    let my = center(y, n);
    let (mut cross, mut xx, mut yy) = (Sum::new(), Sum::new(), Sum::new());
    for (&a, &b) in x.iter().zip(y) {
        let dx = a - mx;
        let dy = b - my;
        cross.add(dx * dy);
        xx.add(dx * dx);
        yy.add(dy * dy);
    }
    let (sxy, sxx, syy) = (cross.value(), xx.value(), yy.value());
    if sxx == T::ZERO || syy == T::ZERO {
        return Err(no_value("zero variance"));
    }
    // Equal factors simplify exactly, preserving unit correlation of identical ranks.
    let denominator = if sxx == syy {
        sxx
    } else {
        sxx.sqrt() * syy.sqrt()
    };
    bounded(sxy / denominator)
}

fn check_pair<T: Float>(x: &[T], y: &[T]) -> Result<T, Error> {
    let n = check_data("x", x, 2)?;
    if y.len() != x.len() {
        return Err(invalid("y", "must have the same length as x"));
    }
    check_data("y", y, 2)?;
    Ok(n)
}

fn center<T: Float>(data: &[T], n: T) -> T {
    let mut sum = Sum::new();
    for &v in data {
        sum.add(v);
    }
    let mean = sum.value() / n;
    let mut correction = Sum::new();
    for &v in data {
        correction.add(v - mean);
    }
    mean + correction.value() / n
}

fn bounded<T: Float>(r: T) -> Result<T, Error> {
    // Check before clamping: a NaN must not become a finite endpoint.
    let r = value(r)?;
    value(r.max(-T::ONE).min(T::ONE))
}

/// Measures whether paired values rise or fall together by rank. Use it when order matters more than straight-line distance.
/// Spearman's rho: Pearson's correlation of tie-averaged ranks.
/// Requires equal slice lengths, at least two finite values and exact counts.
/// Uses at least `3 * x.len()` scratch elements; sorts a copy in the first
/// `x.len()` elements of the caller's scratch, leaving both inputs unchanged.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid `x`, `y`, then insufficient `scratch`;
/// `NoValue` for constant ranks or a nonfinite result.
/// # Example
/// ```
/// let r = ricemath_descriptive_stats::correlation::spearman(
///     &[1.0_f64, 3.0, 2.0], &[2.0, 6.0, 4.0], &mut [0.0; 9])?;
/// assert_eq!(r, 1.0);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`crate::spearman_test()`]; reading: [Spearman's rank correlation coefficient](https://en.wikipedia.org/wiki/Spearman%27s_rank_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/correlation.md#spearman`.
pub fn spearman<T: Float>(x: &[T], y: &[T], scratch: &mut [T]) -> Result<T, Error> {
    check_pair(x, y)?;
    let n = x.len();
    let need = n
        .checked_mul(3)
        .ok_or_else(|| invalid("scratch", "length overflow"))?;
    check_len("scratch", scratch.len(), need)?;
    let (sorted, ranks) = scratch.split_at_mut(n);
    let (rx, rest) = ranks.split_at_mut(n);
    let (ry, _) = rest.split_at_mut(n);
    sorted.copy_from_slice(x);
    sorted.sort_unstable_by(T::total_cmp);
    for (rank, &v) in rx.iter_mut().zip(x) {
        *rank = sorted_rank(sorted, v);
    }
    sorted.copy_from_slice(y);
    sorted.sort_unstable_by(T::total_cmp);
    for (rank, &v) in ry.iter_mut().zip(y) {
        *rank = sorted_rank(sorted, v);
    }
    pearson(rx, ry)
}

/// Measures agreement between pairs of rankings while accounting for ties. Use it for association based on relative order.
/// Kendall's `tau_b = (nc - nd) / (sqrt(n0 - n1) sqrt(n0 - n2))`.
/// Here `nc`, `nd` count concordant/discordant pairs; `n1`, `n2` count ties
/// in each input and `n0 = n (n - 1) / 2`. Runs in quadratic time.
/// Requires equal lengths, at least two finite values and an exact pair count.
/// Does not sort the inputs or require scratch storage.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid `x`, then `y`, then an inexact pair count
/// (named `x`); `NoValue` for a constant input or a nonfinite result.
/// # Example
/// ```
/// assert_eq!(ricemath_descriptive_stats::correlation::kendall_tau_b(
///     &[1.0_f64, 2.0], &[4.0, 3.0]), Ok(-1.0));
/// ```
///
/// # See also
/// [`crate::kendall_tau_b_merge()`]; reading: [Kendall rank correlation coefficient](https://en.wikipedia.org/wiki/Kendall_rank_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/correlation.md#kendall_tau_b`.
/// - Kendall, M. G. (1945), The treatment of ties in ranking problems; locator: missing; not read.
pub fn kendall_tau_b<T: Float>(x: &[T], y: &[T]) -> Result<T, Error> {
    check_pair(x, y)?;
    let n = x.len();
    let (a, b) = if n % 2 == 0 {
        (n / 2, n - 1)
    } else {
        (n, (n - 1) / 2)
    };
    let pairs = a
        .checked_mul(b)
        .and_then(count_of::<T>)
        .ok_or_else(|| invalid("x", "pair count is not exact in this type"))?;
    let (mut nc, mut nd, mut n1, mut n2) = (T::ZERO, T::ZERO, T::ZERO, T::ZERO);
    for (i, (&xi, &yi)) in x.iter().zip(y).enumerate() {
        for (&xj, &yj) in x.iter().zip(y).skip(i + 1) {
            if xi == xj {
                n1 = n1 + T::ONE;
            }
            if yi == yj {
                n2 = n2 + T::ONE;
            }
            if xi != xj && yi != yj {
                if (xi < xj) == (yi < yj) {
                    nc = nc + T::ONE;
                } else {
                    nd = nd + T::ONE;
                }
            }
        }
    }
    let (fx, fy) = (pairs - n1, pairs - n2);
    if fx == T::ZERO || fy == T::ZERO {
        return Err(no_value("all pairs tied in an input"));
    }
    let denominator = if fx == fy { fx } else { fx.sqrt() * fy.sqrt() };
    bounded((nc - nd) / denominator)
}
/// Measures rank agreement with a faster counting method for large samples. Use it when caller-owned working space is available.
/// Kendall's tau-b using pair heapsort and merge-sort inversion counting, in `O(n log n)`.
/// Requires equal lengths, at least two finite values, and exact pair counts as in
/// [`kendall_tau_b`]. Signed zeros are ties. Neither input is modified.
/// Uses the first `3 * x.len()` elements of caller scratch; extra elements are untouched.
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
/// # Errors
/// Returns `InvalidInput` for invalid `x`, then `y`, inexact pair counts (`x`), or
/// insufficient `scratch`, and `NoValue` when all pairs are tied in either input.
/// # Example
/// ```
/// let mut scratch = [0.0_f64; 9];
/// let tau = ricemath_descriptive_stats::correlation::kendall_tau_b_merge(
///     &[1.0, 2.0, 3.0], &[3.0, 2.0, 1.0], &mut scratch);
/// assert_eq!(tau, Ok(-1.0));
/// ```
///
/// # See also
/// [`crate::kendall_tau_b()`]; reading: [Kendall rank correlation coefficient](https://en.wikipedia.org/wiki/Kendall_rank_correlation_coefficient).
///
/// # References
///
/// Method: `docs/methods/correlation.md#kendall_tau_b_merge`.
/// - Knight, W. R. (1966), A Computer Method for Calculating Kendall's Tau with Ungrouped Data; locator: missing; not read.
pub fn kendall_tau_b_merge<T: Float>(x: &[T], y: &[T], scratch: &mut [T]) -> Result<T, Error> {
    check_pair(x, y)?;
    let n = x.len();
    let (a, b) = if n % 2 == 0 {
        (n / 2, n - 1)
    } else {
        (n, (n - 1) / 2)
    };
    let pairs = a
        .checked_mul(b)
        .and_then(count_of::<T>)
        .ok_or_else(|| invalid("x", "pair count is not exact in this type"))?;
    let need = n
        .checked_mul(3)
        .ok_or_else(|| invalid("scratch", "length overflow"))?;
    check_len("scratch", scratch.len(), need)?;
    let (sx, rest) = scratch.split_at_mut(n);
    let (sy, rest) = rest.split_at_mut(n);
    let (buffer, _) = rest.split_at_mut(n);
    sx.copy_from_slice(x);
    sy.copy_from_slice(y);
    pair_sort(sx, sy);
    let n1 = tied_pairs(sx.iter().map(|&v| (v, T::ZERO)));
    let n3 = tied_pairs(sx.iter().copied().zip(sy.iter().copied()));
    let nd = merge_inversions(sy, buffer);
    let n2 = tied_pairs(sy.iter().map(|&v| (v, T::ZERO)));
    let (fx, fy) = (pairs - n1, pairs - n2);
    if fx == T::ZERO || fy == T::ZERO {
        return Err(no_value("all pairs tied in an input"));
    }
    let denominator = if fx == fy { fx } else { fx.sqrt() * fy.sqrt() };
    bounded((pairs - n1 - n2 + n3 - T::TWO * nd) / denominator)
}

fn tied_pairs<T: Float>(values: impl Iterator<Item = (T, T)>) -> T {
    let (mut previous, mut run, mut total) = (None, T::ZERO, T::ZERO);
    for pair in values {
        if previous == Some(pair) {
            total = total + run;
            run = run + T::ONE;
        } else {
            run = T::ONE;
        }
        previous = Some(pair);
    }
    total
}

fn pair_less<T: Float>(x: &[T], y: &[T], i: usize, j: usize) -> bool {
    match (x.get(i).zip(y.get(i)), x.get(j).zip(y.get(j))) {
        (Some((&xi, &yi)), Some((&xj, &yj))) => xi < xj || (xi == xj && yi < yj),
        _ => false,
    }
}

fn pair_sift<T: Float>(x: &mut [T], y: &mut [T], mut root: usize, end: usize) {
    while root < end / 2 {
        let mut child = 2 * root + 1;
        if child + 1 < end && pair_less(x, y, child, child + 1) {
            child += 1;
        }
        if !pair_less(x, y, root, child) {
            break;
        }
        x.swap(root, child);
        y.swap(root, child);
        root = child;
    }
}

fn pair_sort<T: Float>(x: &mut [T], y: &mut [T]) {
    for root in (0..x.len() / 2).rev() {
        pair_sift(x, y, root, x.len());
    }
    for end in (1..x.len()).rev() {
        x.swap(0, end);
        y.swap(0, end);
        pair_sift(x, y, 0, end);
    }
}

fn merge_inversions<T: Float>(values: &mut [T], buffer: &mut [T]) -> T {
    let (mut width, mut inversions) = (1, T::ZERO);
    while width < values.len() {
        for (source, dest) in values.chunks(2 * width).zip(buffer.chunks_mut(2 * width)) {
            let (left, right) = source.split_at(width.min(source.len()));
            let (mut left, mut right) = (left.iter().peekable(), right.iter().peekable());
            for slot in dest {
                let take_right = match (left.peek(), right.peek()) {
                    (Some(l), Some(r)) => r < l,
                    (None, Some(_)) => true,
                    _ => false,
                };
                *slot = if take_right {
                    inversions = inversions + count_of::<T>(left.len()).unwrap_or(T::NAN);
                    right.next()
                } else {
                    left.next()
                }
                .copied()
                .unwrap_or(T::NAN);
            }
        }
        values.copy_from_slice(buffer);
        width *= 2;
    }
    inversions
}

#[rustfmt::skip]
#[path = "generated/correlation.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::*;

    // Compensated mean: the residual correction is added (not subtracted) and divided by n.
    // The values 1, 1, 1 + 2^-52 have the true mean 1 + 2^-52 / 3, whose nearest double is 1.
    #[test]
    fn center_adds_the_divided_correction() {
        let data = [1.0_f64, 1.0, 1.0 + f64::EPSILON];
        assert_eq!(center(&data, 3.0), 1.0);
    }

    // Equal pairs are not less than each other; the order is by x, then by y.
    #[test]
    fn pair_less_is_strict_on_equal_pairs() {
        let (x, y) = ([1.0_f64, 1.0, 1.0], [2.0, 2.0, 3.0]);
        assert!(!pair_less(&x, &y, 0, 1));
        assert!(!pair_less(&x, &y, 1, 0));
        assert!(pair_less(&x, &y, 0, 2));
        assert!(!pair_less(&x, &y, 2, 0));
    }

    // a = 1, b = 3, x = 1/2 makes the first denominator exactly zero.
    // The exact value is I_x(1, 3) = 1 - (1 - x)^3 = 7/8.
    #[test]
    fn beta_lower_keeps_a_zero_denominator_finite() {
        let v = beta_lower(1.0, 3.0, 0.5).unwrap();
        assert!((v - 0.875).abs() <= 8.0 * f64::EPSILON);
    }

    // n = 5: a = 3/2 and the switch is at w = 3/4. Below it the code uses the
    // complement 1 - I(1/2, a, r^2); at w = 3/4 (r = 1/2) it uses I(a, 1/2, w).
    #[test]
    fn correlation_test_switches_branch_above_the_limit_only() {
        let a = 1.5;
        let low = correlation_test(0.1_f64, 5.0, Alternative::TwoSided).unwrap();
        let expected = 1.0 - beta_lower(0.5, a, 0.1 * 0.1).unwrap();
        assert_eq!(low.p_value.to_bits(), expected.to_bits());
        let edge = correlation_test(0.5_f64, 5.0, Alternative::TwoSided).unwrap();
        let expected = beta_lower(a, 0.5, 0.75).unwrap();
        assert_eq!(edge.p_value.to_bits(), expected.to_bits());
        // Exact: Student t with 3 degrees of freedom at t = 1 gives
        // p = 1 - 2 (sqrt(3) / (4 pi) + 1 / 6).
        let exact = 1.0 - 2.0 * (libm::sqrt(3.0) / (4.0 * core::f64::consts::PI) + 1.0 / 6.0);
        assert!((edge.p_value - exact).abs() <= 1e-14);
    }
}
