//! The Wilcoxon signed-rank test of one sample of differences.
//!
//! Row `WILCOXON-SIGNED-RANK`; replay and property tests are in `tests/wilcoxon.rs`.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn wilcoxon<T: Float>(data: &[T], zero: ZeroMethod, alternative: Alternative, method: Method, continuity: bool, scratch: &mut [T]) -> Result<TestResult<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `wilcoxon`
//! (`a1` zero rule, `a2` alternative, `a3` method, `a4` continuity: `common::zero`,
//! `common::alternative`, `common::method`, `common::flag`; fields `statistic` and
//! `p_value`).
//!
//! `data` holds the differences (for paired samples the caller forms `x_i - y_i`).
//! Inputs, in this order: `crate::error::check_data("data", data, 1)`, the scratch length
//! (`crate::error::check_len("scratch", ..)`: `n`; `Method::Exact`: also
//! `floor(r (r + 1) / 4) + 1` with `r` the count of ranked values below), then the rules of
//! the exact method (`InvalidInput "method"`): no zero among the ranked values, no tie among
//! the nonzero `|d|`, and `r < MANTISSA_DIGITS` (so every count is below `2^r`, exact).
//!
//! Method:
//! - Zero rule: `Wilcox` drops the zeros (`r` = the count of nonzero values; `r = 0`:
//!   `NoValue`); `Pratt` and `Zsplit` rank all `r = n` values.
//! - Ranks: copy the `|d|` of the ranked values into `scratch[..r]`, sort, and take each
//!   tie-averaged rank with `crate::support::sorted_rank`. Statistic `T+` = the sum of the
//!   ranks of the positive differences; `Zsplit` adds half of the ranks of the zeros. (scipy
//!   reports `min(T+, T-)` for the two-sided test; this crate reports `T+` always.)
//! - Exact (`r` values, no zero, no tie): the frequencies of `T+` for `t = 0 ..=
//!   floor(r (r + 1) / 4)` in `scratch` (reuse it after `T+`): start `c = [1, 0, ..]`; for
//!   `i = 1 ..= r`, descending `k`: `c[k] += c[k - i]` (the product of `(1 + q^i)`). The
//!   total is `2^r`; use the symmetry `P(T >= t) = P(T <= r (r + 1) / 2 - t)`. Less:
//!   `P(T <= t)`; greater: `P(T >= t)`; two-sided `min(1, 2 min(..))`. `continuity` has no
//!   effect.
//! - Asymptotic: `Wilcox` and `Zsplit`: `mu = r (r + 1) / 4`, `sigma^2 = r (r + 1) (2 r + 1)
//!   / 24 - T / 48` with `T = crate::support::tie_sum` of the sorted `|d|` (zeros included
//!   for `Zsplit`). `Pratt` (`n0` zeros): `mu = (n (n + 1) - n0 (n0 + 1)) / 4`,
//!   `sigma^2 = (n (n + 1) (2 n + 1) - n0 (n0 + 1) (2 n0 + 1)) / 24 - T / 48` with `T` the
//!   tie sum of the nonzero `|d|` only. `sigma = 0`: `NoValue`. Then `z` and `p` as in the
//!   module doc of `crate::mann_whitney` (`c = 1/2` when `continuity`).
//! - `TestResult { statistic: T+, p_value }`.
//!
//! The `x` column is scipy `wilcoxon` (`zero_method`, `correction`, `alternative`,
//! `method`); its statistic only for the one-sided tests.

use crate::error::{Error, check_data, check_len, invalid, no_value};
use crate::float::Float;
use crate::support::{Sum, count_of, normal_sf, sorted_rank, tie_sum};
use crate::types::{Alternative, Method, TestResult, ZeroMethod};

/// Compares positive and negative paired changes using their ranks. Use it to test whether paired measurements tend to change in one direction.
/// Tests differences using the sum `T+` of positive tie-averaged absolute ranks.
///
/// `Wilcox` drops zeros, `Pratt` ranks them but omits their ranks, and `Zsplit`
/// assigns half their ranks to each sign. Exact probabilities use the coefficients
/// of `product (1 + q^i)`; the normal approximation corrects its variance for ties
/// and the zero rule. Continuity correction applies only to the approximation.
/// The statistic is `T+` for every alternative. Data must be finite and nonempty.
/// This function sorts only scratch space; it leaves `data` unchanged.
///
/// Scratch needs at least `data.len()` elements and, for `Exact`, also
/// `floor(r * (r + 1) / 4) + 1`, where `r` excludes zeros only for `Wilcox`.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `"data"`, short `"scratch"`, or
/// `"method"` when exact ranks include zeros, tied magnitudes, or
/// `r >= T::MANTISSA_DIGITS`. Returns [`Error::NoValue`] when Wilcox drops every
/// value or the normal variance is zero.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Alternative, Method, ZeroMethod, wilcoxon::wilcoxon};
/// let r = wilcoxon(&[1.0_f64, 2.0, 3.0], ZeroMethod::Wilcox,
///     Alternative::Greater, Method::Exact, false, &mut [0.0; 4]).unwrap();
/// assert_eq!(r.statistic, 6.0);
/// assert_eq!(r.p_value, 0.125); // Exactly one of eight sign assignments.
/// ```
///
/// # See also
/// [`crate::mann_whitney()`]; reading: [Wilcoxon signed-rank test](https://en.wikipedia.org/wiki/Wilcoxon_signed-rank_test).
///
/// # References
///
/// Method: `docs/methods/wilcoxon.md#wilcoxon`.
/// - Wilcoxon, F. (1945), Individual Comparisons by Ranking Methods; locator: missing; not read.
/// - Pratt, J. W. (1959), Remarks on Zeros and Ties in the Wilcoxon Signed Rank Procedures; locator: missing; not read.
pub fn wilcoxon<T: Float>(
    data: &[T],
    zero: ZeroMethod,
    alternative: Alternative,
    method: Method,
    continuity: bool,
    scratch: &mut [T],
) -> Result<TestResult<T>, Error> {
    check_data("data", data, 1)?;
    check_len("scratch", scratch.len(), data.len())?;
    let zeros = data.iter().filter(|&&v| v == T::ZERO).count();
    let r = if zero == ZeroMethod::Wilcox {
        data.len() - zeros
    } else {
        data.len()
    };
    let needed = if method == Method::Exact {
        r.checked_add(1)
            .and_then(|next| r.checked_mul(next))
            .and_then(|product| (product / 4).checked_add(1))
            .ok_or_else(|| invalid("scratch", "required length overflows"))?
    } else {
        r
    };
    check_len("scratch", scratch.len(), needed)?;
    if r == 0 {
        return Err(no_value("no nonzero differences"));
    }
    let ranks = scratch
        .get_mut(..r)
        .ok_or_else(|| invalid("scratch", "is too short"))?;
    for (out, &v) in ranks.iter_mut().zip(
        data.iter()
            .filter(|&&v| zero != ZeroMethod::Wilcox || v != T::ZERO),
    ) {
        *out = v.abs();
    }
    ranks.sort_unstable_by(Float::total_cmp);
    if method == Method::Exact
        && (r >= usize::try_from(T::MANTISSA_DIGITS).unwrap_or(0)
            || ranks.first().is_some_and(|&v| v == T::ZERO)
            || ranks.windows(2).any(|w| matches!(w, [a, b] if a == b)))
    {
        return Err(invalid(
            "method",
            "exact requires distinct nonzero ranks and an exact count",
        ));
    }
    let mut positive = Sum::new();
    for &v in data {
        if v > T::ZERO {
            positive.add(sorted_rank(ranks, v.abs()));
        } else if v == T::ZERO && zero == ZeroMethod::Zsplit {
            positive.add(sorted_rank(ranks, T::ZERO) * T::HALF);
        }
    }
    let statistic = positive.value();
    let p_value = if method == Method::Exact {
        exact(
            statistic,
            r,
            alternative,
            scratch
                .get_mut(..needed)
                .ok_or_else(|| invalid("scratch", "is too short"))?,
        )
    } else {
        let ranked = count_of::<T>(r).unwrap_or(T::NAN);
        let n0 = count_of::<T>(zeros).unwrap_or(T::NAN);
        approximate(
            statistic,
            ranked,
            if zero == ZeroMethod::Pratt {
                n0
            } else {
                T::ZERO
            },
            tie_sum(if zero == ZeroMethod::Pratt {
                ranks.get(zeros..).unwrap_or_default()
            } else {
                ranks
            }),
            alternative,
            continuity,
        )?
    };
    Ok(TestResult { statistic, p_value })
}

fn exact<T: Float>(statistic: T, r: usize, alternative: Alternative, frequencies: &mut [T]) -> T {
    frequencies.fill(T::ZERO);
    if let Some(first) = frequencies.first_mut() {
        *first = T::ONE;
    }
    let mut total = T::ONE;
    for i in 1..=r {
        for k in (i..frequencies.len()).rev() {
            let previous = frequencies.get(k - i).copied().unwrap_or(T::ZERO);
            if let Some(current) = frequencies.get_mut(k) {
                *current = *current + previous;
            }
        }
        total = total * T::TWO;
    }
    let count = count_of::<T>(r).unwrap_or(T::NAN);
    let rank_sum = count * (count + T::ONE) * T::HALF;
    let less = cdf(statistic, rank_sum, total, frequencies);
    let greater = cdf(rank_sum - statistic, rank_sum, total, frequencies);
    match alternative {
        Alternative::Less => less,
        Alternative::Greater => greater,
        Alternative::TwoSided => (T::TWO * less.min(greater)).min(T::ONE),
    }
}

fn cdf<T: Float>(limit: T, rank_sum: T, total: T, frequencies: &[T]) -> T {
    let complement = limit > rank_sum * T::HALF;
    let cutoff = if complement {
        rank_sum - limit - T::ONE
    } else {
        limit
    };
    let mut sum = Sum::new();
    let mut k = T::ZERO;
    for &frequency in frequencies {
        if k > cutoff {
            break;
        }
        sum.add(frequency);
        k = k + T::ONE;
    }
    let probability = sum.value() / total;
    if complement {
        T::ONE - probability
    } else {
        probability
    }
}

fn approximate<T: Float>(
    statistic: T,
    r: T,
    n0: T,
    ties: T,
    alternative: Alternative,
    continuity: bool,
) -> Result<T, Error> {
    let mean = (r * (r + T::ONE) - n0 * (n0 + T::ONE)) / T::from_f64(4.0);
    let variance = (r * (r + T::ONE) * (T::TWO * r + T::ONE)
        - n0 * (n0 + T::ONE) * (T::TWO * n0 + T::ONE))
        / T::from_f64(24.0)
        - ties / T::from_f64(48.0);
    if variance <= T::ZERO {
        return Err(no_value("normal variance is zero"));
    }
    let sigma = variance.sqrt();
    let c = if continuity { T::HALF } else { T::ZERO };
    let delta = statistic - mean;
    Ok(match alternative {
        Alternative::Less => normal_sf(-(delta + c) / sigma),
        Alternative::Greater => normal_sf((delta - c) / sigma),
        Alternative::TwoSided => (T::TWO * normal_sf((delta.abs() - c) / sigma)).min(T::ONE),
    })
}

#[rustfmt::skip]
#[path = "generated/wilcoxon.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::cdf;

    #[test]
    fn cdf_at_the_middle_limit_sums_from_below() {
        // limit equals half the rank sum: the direct sum is used, not the complement.
        let frequencies = [1.0_f64, 2.0, 5.0];
        assert_eq!(cdf(1.0, 2.0, 8.0, &frequencies), 3.0 / 8.0);
        // above the middle the complement is used.
        assert_eq!(cdf(2.0, 2.0, 8.0, &frequencies), 1.0);
    }
}
