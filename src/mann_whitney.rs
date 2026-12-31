//! The Mann-Whitney U test (Wilcoxon rank-sum test) of two independent samples.
//!
//! Row `MANN-WHITNEY`; replay and property tests in `tests/mann_whitney.rs`.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn mann_whitney<T: Float>(x: &[T], y: &[T], alternative: Alternative, method: Method, continuity: bool, scratch: &mut [T]) -> Result<TestResult<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `mann_whitney` (`a1` alternative, `a2` method, `a3` continuity: `common::alternative`,
//! `common::method`, `common::flag`; fields `statistic` and `p_value`).
//!
//! Inputs, in this order: `crate::error::check_data("x", x, 1)`, `check_data("y", y, 1)`
//! (`m = x.len()`, `n = y.len()`, `N = m + n`, exact counts), the scratch length
//! (`crate::error::check_len("scratch", ..)`: `N`; `Method::Exact`: also
//! `floor(m n / 2) + 1`), then the rules of the exact method (`InvalidInput "method"`): no
//! tie in the pooled data, and `C(N, m) <= 2^(MANTISSA_DIGITS - 2)` (compute `C(n + i, i)`
//! for `i = 1 ..= m` in `u128` with checked arithmetic and stop above the limit).
//!
//! Method:
//! - Statistic: `U = R_x - m (m + 1) / 2`, `R_x` the sum of the tie-averaged ranks of `x` in
//!   the pooled sample. Copy `x` and `y` into `scratch[..N]`, sort it
//!   (`sort_unstable_by(Float::total_cmp)`), and get each rank with
//!   `crate::support::sorted_rank`. `U` is exact (half integers).
//! - Exact (no ties): the frequencies `c[u]` of `U` under the null hypothesis for
//!   `u = 0 ..= floor(m n / 2)` in `scratch` (reuse it after `U`): start `c = [1, 0, ..]`;
//!   for `i = 1 ..= m`: multiply by `(1 - q^(n + i))` (descending `k`:
//!   `c[k] -= c[k - n - i]`), then divide by `(1 - q^i)` (ascending `k`: `c[k] += c[k - i]`).
//!   All values are whole numbers below `2^(MANTISSA_DIGITS - 1)`, so the steps are exact.
//!   `P(U <= u)` is the sum of `c[0 ..= u]` over `C(N, m)`; use the symmetry
//!   `P(U >= u) = P(U <= m n - u)`. Less: `P(U <= u)`; greater: `P(U >= u)`; two-sided:
//!   `min(1, 2 min(P(U <= u), P(U >= u)))`. `continuity` has no effect.
//! - Asymptotic: `mu = m n / 2`, `sigma^2 = m n / 12 (N + 1 - T / (N (N - 1)))` with
//!   `T = crate::support::tie_sum` of the sorted pooled data; `sigma = 0`: `NoValue`.
//!   `c = 1/2` when `continuity`, else 0. Less: `z = (U - mu + c) / sigma`, `p = Phi(z) =
//!   normal_sf(-z)`; greater: `z = (U - mu - c) / sigma`, `p = normal_sf(z)`; two-sided:
//!   `z = (|U - mu| - c) / sigma`, `p = min(1, 2 normal_sf(z))`
//!   (`crate::support::normal_sf`).
//! - `TestResult { statistic: U, p_value }`.
//!
//! The `x` column is scipy `mannwhitneyu` (it reports the `U` of the first sample).

use crate::error::{Error, check_data, check_len, invalid, no_value};
use crate::float::Float;
use crate::support::{Sum, count_of, normal_sf, sorted_rank, tie_sum};
use crate::types::{Alternative, Method, TestResult};

/// Compares the ranks of two independent groups. Use it to test for a difference in their relative ordering.
/// Tests two independent samples, reporting `U = R_x - m (m + 1) / 2`.
///
/// Exact probabilities use the Gaussian binomial frequencies without ties. The
/// normal approximation uses variance `m n / 12 (N + 1 - sum(t^3-t)/(N(N-1)))`
/// and an optional half-unit continuity correction. Two-sided exact probabilities
/// are twice the smaller inclusive tail, capped at one.
///
/// Both samples must be nonempty and finite. Neither sample is changed: only the
/// pooled copy in `scratch` is sorted. Scratch needs at least `N = m + n` elements,
/// and for the exact method also at least `floor(m n / 2) + 1` elements (the larger
/// of these two lengths suffices). Continuity has no effect on exact probabilities.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"` or `"y"` for invalid samples or inexact
/// lengths, `"scratch"` for insufficient space or unrepresentable buffer sizes,
/// and `"method"` for exact tests with pooled ties or
/// `C(m + n, m) > 2^(T::MANTISSA_DIGITS - 2)`.
/// [`Error::NoValue`] means the asymptotic variance is zero.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Alternative, Method, mann_whitney::mann_whitney};
/// let r = mann_whitney(&[1.0_f64], &[2.0, 3.0], Alternative::Less,
///     Method::Exact, false, &mut [0.0; 3]).unwrap();
/// assert_eq!(r.statistic, 0.0);
/// assert!((r.p_value - 1.0 / 3.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`crate::hodges_lehmann_shift()`]; reading: [Mann–Whitney U test](https://en.wikipedia.org/wiki/Mann%E2%80%93Whitney_U_test).
///
/// # References
///
/// Method: `docs/methods/mann_whitney.md#mann_whitney`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 7.3.5; taken from another text; the work itself was not read.
/// - Mann, H. B. (1947), On a Test of Whether one of Two Random Variables is Stochastically Larger than the Other; locator: missing; not read.
pub fn mann_whitney<T: Float>(
    x: &[T],
    y: &[T],
    alternative: Alternative,
    method: Method,
    continuity: bool,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error> {
    let m = check_data("x", x, 1)?;
    let n = check_data("y", y, 1)?;
    let size_error = || invalid("scratch", "required size is not representable");
    let size = x.len().checked_add(y.len()).ok_or_else(size_error)?;
    let pooled_count = count_of::<T>(size).ok_or_else(size_error)?;
    check_len("scratch", scratch.len(), size)?;
    let half_size = if method == Method::Exact {
        let product = x.len().checked_mul(y.len()).ok_or_else(size_error)?;
        let length = product / 2 + 1;
        check_len("scratch", scratch.len(), length)?;
        length
    } else {
        0
    };
    let pooled = scratch.get_mut(..size).unwrap_or_default();
    for (slot, &v) in pooled.iter_mut().zip(x.iter().chain(y)) {
        *slot = v;
    }
    pooled.sort_unstable_by(Float::total_cmp);
    let total = if method == Method::Exact {
        if pooled.windows(2).any(|w| matches!(w, [a, b] if a == b)) {
            return Err(invalid("method", "exact tests require no pooled ties"));
        }
        exact_total::<T>(x.len(), y.len())?
    } else {
        T::ZERO
    };
    let mut ranks = Sum::new();
    for &v in x {
        ranks.add(sorted_rank(pooled, v));
    }
    let statistic = ranks.value() - m * (m + T::ONE) * T::HALF;
    let p_value = match method {
        Method::Exact => {
            let frequencies = scratch.get_mut(..half_size).unwrap_or_default();
            exact_frequencies(x.len(), y.len(), frequencies);
            let less = exact_cdf(frequencies, statistic, m * n, total);
            let greater = exact_cdf(frequencies, m * n - statistic, m * n, total);
            match alternative {
                Alternative::Less => less,
                Alternative::Greater => greater,
                Alternative::TwoSided => (T::TWO * less.min(greater)).min(T::ONE),
            }
        }
        Method::Asymptotic => {
            let variance = m * n / T::from_f64(12.0)
                * (pooled_count + T::ONE
                    - tie_sum(pooled) / (pooled_count * (pooled_count - T::ONE)));
            if variance <= T::ZERO {
                return Err(no_value("the pooled ranks have zero variance"));
            }
            let delta = statistic - m * n * T::HALF;
            let c = if continuity { T::HALF } else { T::ZERO };
            let sigma = variance.sqrt();
            match alternative {
                Alternative::Less => normal_sf(-(delta + c) / sigma),
                Alternative::Greater => normal_sf((delta - c) / sigma),
                Alternative::TwoSided => {
                    (T::TWO * normal_sf((delta.abs() - c) / sigma)).min(T::ONE)
                }
            }
        }
    };
    Ok(TestResult { statistic, p_value })
}

/// Checks the binomial count in integer arithmetic before converting it to `T`.
fn exact_total<T: Float>(m: usize, n: usize) -> Result<T, Error> {
    let error = || invalid("method", "exact null counts exceed the type's limit");
    let limit = 1_u128 << (T::MANTISSA_DIGITS - 2);
    let mut count = 1_u128;
    for i in 1..=m {
        let numerator = u64::try_from(n + i).map_err(|_| error())?;
        let denominator = u64::try_from(i).map_err(|_| error())?;
        count =
            count.checked_mul(u128::from(numerator)).ok_or_else(error)? / u128::from(denominator);
        if count > limit {
            return Err(error());
        }
    }
    // The checked count fits the float significand even on 32-bit targets.
    let high = u32::try_from(count >> 32).map_err(|_| error())?;
    let low = u32::try_from(count & u128::from(u32::MAX)).map_err(|_| error())?;
    Ok(T::from_f64(
        f64::from(high) * (f64::from(u32::MAX) + 1.0) + f64::from(low),
    ))
}

/// Forms the lower half of the Gaussian binomial polynomial in place.
fn exact_frequencies<T: Float>(m: usize, n: usize, c: &mut [T]) {
    c.fill(T::ZERO);
    if let Some(first) = c.first_mut() {
        *first = T::ONE;
    }
    for i in 1..=m {
        for k in (n + i..c.len()).rev() {
            let previous = c.get(k - n - i).copied().unwrap_or(T::ZERO);
            if let Some(slot) = c.get_mut(k) {
                *slot = *slot - previous;
            }
        }
        for k in i..c.len() {
            let previous = c.get(k - i).copied().unwrap_or(T::ZERO);
            if let Some(slot) = c.get_mut(k) {
                *slot = *slot + previous;
            }
        }
    }
}

/// Inclusive lower tail, reflecting upper-half thresholds about the midpoint.
fn exact_cdf<T: Float>(c: &[T], u: T, product: T, total: T) -> T {
    let reflected = u > product * T::HALF;
    let end = if reflected { product - u - T::ONE } else { u };
    let mut sum = Sum::new();
    let mut k = T::ZERO;
    for &frequency in c {
        if k > end {
            break;
        }
        sum.add(frequency);
        k = k + T::ONE;
    }
    if reflected {
        (total - sum.value()) / total
    } else {
        sum.value() / total
    }
}

#[rustfmt::skip]
#[path = "generated/mann_whitney.rs"]
mod forms;
pub use forms::*;
