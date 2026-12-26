//! Fisher's exact test of a 2x2 contingency table.
//!
//! Implemented for row `FISHER-EXACT`, with replay and property tests in
//! `tests/fisher.rs` and the specification in `spec/fisher.yaml`.
//!
//! Function to write (keep the signature exactly):
//!
//! ```text
//! pub fn fisher_exact<T: Float>(table: [[u64; 2]; 2], alternative: Alternative) -> Result<TestResult<T>, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `fisher_exact` (`a1 .. a4` = `a, b, c, d` of the table `[[a, b], [c, d]]`, convert each
//! with `common::count`; `a5` the alternative, `common::alternative`; fields `statistic` and
//! `p_value`).
//!
//! Input: the total `N = a + b + c + d` (checked `u64` addition) must be below
//! `2^MANTISSA_DIGITS` (`crate::support::count_of`), else `InvalidInput "table"`.
//!
//! Method:
//! - Margins `r1 = a + b`, `r2 = c + d`, `c1 = a + c`. Under the null hypothesis the top
//!   left cell `A` is hypergeometric: `P(A = t) = C(r1, t) C(r2, c1 - t) / C(N, c1)` for
//!   `t` from `max(0, c1 - r2)` to `min(r1, c1)`.
//! - Less: `P(A <= a)`; greater: `P(A >= a)`; two-sided: the sum of `P(A = t)` over the
//!   tables with `P(A = t) <= P(A = a) (1 + 1e-7)` (the relative tolerance 1e-7 keeps tables
//!   of equal probability together when rounding separates them; it is the documented rule
//!   of this crate). Cap the result at 1.
//! - Suggested evaluation: the ratios `P(t + 1) / P(t) = (r1 - t) (c1 - t) / ((t + 1)
//!   (r2 - c1 + t + 1))` from the mode outward, with weights relative to the mode and the
//!   sum of all weights as the normalizer; a weight below the smallest normal value may
//!   stop the walk. `ln_gamma` sums are also correct within the bound. Each fixture
//!   `p_value` row has `scale = p (1 + sum of |ln Gamma|)` of the nine factorials (the
//!   condition of that product), `k = 64`; a p-value below the smallest normal value is not
//!   in the fixtures.
//! - Statistic: the sample odds ratio `(a d) / (b c)` in `T`: infinite when `b c = 0` and
//!   `a d > 0`; NaN when both products are 0 (as scipy). The fixtures hold only finite odds
//!   ratios; a route P test checks the infinite and the NaN case.
//! - An all-zero margin gives `p = 1`.
//!
//! The `x` column is scipy `fisher_exact`.

use crate::error::invalid;
use crate::support::{Sum, count_of};
use crate::{Alternative, Error, Float, TestResult};

/// Tests association in a table of counts with two rows and two columns. Use it when an exact test with fixed totals suits the question.
/// Fisher's exact test, with sample odds ratio `a d / (b c)` for `[[a, b], [c, d]]`.
///
/// With fixed margins, `P(A = t) = C(a+b, t) C(c+d, a+c-t) / C(N, a+c)`.
/// `Less` sums `P(A <= a)`, `Greater` sums `P(A >= a)`, and `TwoSided` sums
/// probabilities at most `P(A = a) (1 + 1e-7)`. P-values are capped at one.
/// A zero margin gives p-value one. The odds ratio is infinite when `b c = 0 < a d`,
/// and NaN when both products are zero.
///
/// Counts must have total strictly below `2^T::MANTISSA_DIGITS`.
/// No scratch storage is required; the table is passed by value.
///
/// Number type: computes in the caller's type `T`; an `f32` call stays in `f32`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `"table"` if the total overflows `u64`
/// or cannot be counted exactly in `T`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Alternative, Error};
/// use ricemath_descriptive_stats::fisher::fisher_exact;
/// # fn main() -> Result<(), Error> {
/// let result = fisher_exact::<f64>([[1, 1], [1, 1]], Alternative::TwoSided)?;
/// assert_eq!(result.statistic, 1.0);
/// assert_eq!(result.p_value, 1.0);
/// # Ok(())
/// # }
/// ```
///
/// # See also
/// [`crate::fisher_conditional_odds_ratio()`]; reading: [Fisher's exact test](https://en.wikipedia.org/wiki/Fisher%27s_exact_test).
///
/// # References
///
/// Method: `docs/methods/fisher.md#fisher_exact`.
/// - Fisher, R. A. (1922), On the Interpretation of chi-squared from Contingency Tables, and the Calculation of P; locator: missing; not read.
pub fn fisher_exact<T: Float>(
    table: [[u64; 2]; 2],
    alternative: Alternative,
) -> Result<TestResult<T>, Error> {
    let [[a, b], [c, d]] = table;
    let total = table_total(table)?;
    let convert = |n| {
        table_count::<T>(n)
            .ok_or_else(|| invalid("table", "the total must be below 2^MANTISSA_DIGITS"))
    };
    let n = convert(total)?;
    let (a, b, c, d) = (convert(a)?, convert(b)?, convert(c)?, convert(d)?);
    let statistic = (a * d) / (b * c);
    let distribution = Hypergeometric {
        r1: a + b,
        r2: c + d,
        c1: a + c,
    };
    let low = (distribution.c1 - distribution.r2).max(T::ZERO);
    let high = distribution.r1.min(distribution.c1);
    let mode = (((distribution.r1 + T::ONE) * (distribution.c1 + T::ONE) / (n + T::TWO)).floor())
        .max(low)
        .min(high);
    let mut observed = T::ONE;
    let mut t = mode;
    while t != a {
        let up = t < a;
        observed = observed * distribution.ratio(t, up);
        t = if up { t + T::ONE } else { t - T::ONE };
        if observed < T::MIN_POSITIVE {
            break;
        }
    }
    let cutoff = observed * T::from_f64(1.0 + 1e-7);
    let mut total_weight = Sum::new();
    let mut selected = Sum::new();
    let mut add = |t, weight| {
        total_weight.add(weight);
        let include = match alternative {
            Alternative::Less => t <= a,
            Alternative::Greater => t >= a,
            Alternative::TwoSided => weight <= cutoff,
        };
        if include {
            selected.add(weight);
        }
    };
    add(mode, T::ONE);
    for up in [false, true] {
        let bound = if up { high } else { low };
        let mut t = mode;
        let mut weight = T::ONE;
        while t != bound {
            weight = weight * distribution.ratio(t, up);
            t = if up { t + T::ONE } else { t - T::ONE };
            if weight < T::MIN_POSITIVE {
                break;
            }
            add(t, weight);
        }
    }
    Ok(TestResult {
        statistic,
        p_value: (selected.value() / total_weight.value()).min(T::ONE),
    })
}

/// Margins of a hypergeometric distribution; counts have already been checked.
struct Hypergeometric<T> {
    r1: T,
    r2: T,
    c1: T,
}

impl<T: Float> Hypergeometric<T> {
    /// Ratio of the adjacent probability to the probability at `t`.
    fn ratio(&self, t: T, up: bool) -> T {
        if up {
            ((self.r1 - t) * (self.c1 - t)) / ((t + T::ONE) * (self.r2 - (self.c1 - t) + T::ONE))
        } else {
            (t * (self.r2 - (self.c1 - t))) / ((self.r1 - t + T::ONE) * (self.c1 - t + T::ONE))
        }
    }
}

/// Convert a checked table count without restricting it to the pointer width.
fn table_count<T: Float>(n: u64) -> Option<T> {
    if n >= 1_u64 << T::MANTISSA_DIGITS {
        return None;
    }
    let hi = usize::try_from(n >> 32).ok()?;
    let lo = usize::try_from(n & 0xFFFF_FFFF).ok()?;
    Some(count_of::<T>(hi)? * T::from_f64(4_294_967_296.0) + count_of::<T>(lo)?)
}

/// Estimates the odds ratio with table totals held fixed. Use it to describe an association alongside Fisher's test.
/// Conditional maximum likelihood odds ratio for `[[a, b], [c, d]]`.
///
/// Fixed-margin weights are `C(a+b,t) C(c+d,a+c-t) psi^t`; log-odds bisection solves
/// `E_psi[A] = a`. Support endpoints give zero or infinity; a zero margin gives NaN.
/// No scratch storage is needed.
///
/// Number type: solves in `f64` for every `T` and rounds the result once to `T`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"table"` when the total overflows
/// `u64` or is not strictly below `2^T::MANTISSA_DIGITS`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::fisher::fisher_conditional_odds_ratio;
/// // `a` at the lower end of its support gives zero; a zero margin gives NaN.
/// assert_eq!(fisher_conditional_odds_ratio::<f64>([[0, 2], [2, 0]]), Ok(0.0));
/// assert!(fisher_conditional_odds_ratio::<f64>([[0, 0], [1, 1]])?.is_nan());
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`crate::fisher_odds_ratio_interval()`]; reading: [Odds ratio](https://en.wikipedia.org/wiki/Odds_ratio).
///
/// # References
///
/// Method: `docs/methods/fisher.md#fisher_conditional_odds_ratio`.
pub fn fisher_conditional_odds_ratio<T: Float>(table: [[u64; 2]; 2]) -> Result<T, Error> {
    let (distribution, a, low, high) = conditional_table::<T>(table)?;
    let result = if low >= high {
        f64::NAN
    } else if a <= low {
        0.0
    } else if a >= high {
        f64::INFINITY
    } else {
        distribution.solve(a, low, high, None, 0.0)
    };
    Ok(T::from_f64(result))
}

/// Finds lower and upper confidence bounds for an odds ratio with fixed table totals. Use it to describe uncertainty in the association.
/// Exact conditional confidence interval for the odds ratio of a 2x2 table.
///
/// Log-odds bisection inverts inclusive tails at `(1-confidence)/2` for `TwoSided`.
/// One-sided bounds use `1-confidence`: `Less` starts at zero, `Greater` ends at infinity.
/// A zero margin gives `(0, infinity)`. No scratch storage is needed.
///
/// Number type: solves in `f64` for every `T` and rounds each bound once to `T`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `"table"` for overflow or a total
/// not below `2^T::MANTISSA_DIGITS`, then named `"confidence"` unless
/// confidence is finite and strictly between zero and one.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::{Alternative, fisher::fisher_odds_ratio_interval};
/// let open = fisher_odds_ratio_interval([[0, 0], [1, 1]], 0.95_f64, Alternative::TwoSided)?;
/// assert_eq!(open, (0.0, f64::INFINITY));
/// let (lower, _) = fisher_odds_ratio_interval([[1, 1], [1, 1]], 0.95_f64, Alternative::Less)?;
/// assert_eq!(lower, 0.0);
/// let (_, upper) = fisher_odds_ratio_interval([[1, 1], [1, 1]], 0.95_f64, Alternative::Greater)?;
/// assert_eq!(upper, f64::INFINITY);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`crate::fisher_conditional_odds_ratio()`]; reading: [Odds ratio](https://en.wikipedia.org/wiki/Odds_ratio).
///
/// # References
///
/// Method: `docs/methods/fisher.md#fisher_odds_ratio_interval`.
pub fn fisher_odds_ratio_interval<T: Float>(
    table: [[u64; 2]; 2],
    confidence: T,
    alternative: Alternative,
) -> Result<(T, T), Error> {
    let (distribution, a, low, high) = conditional_table::<T>(table)?;
    if !confidence.is_finite() || confidence <= T::ZERO || confidence >= T::ONE {
        return Err(invalid("confidence", "must be finite and in (0, 1)"));
    }
    let mut alpha = 1.0 - confidence.to_f64();
    if alternative == Alternative::TwoSided {
        alpha *= 0.5;
    }
    let lower = if a <= low || alternative == Alternative::Less {
        0.0
    } else {
        distribution.solve(a, low, high, Some(true), alpha)
    };
    let upper = if a >= high || alternative == Alternative::Greater {
        f64::INFINITY
    } else {
        distribution.solve(a, low, high, Some(false), alpha)
    };
    Ok((T::from_f64(lower), T::from_f64(upper)))
}

/// Check counts before converting to the wider arithmetic used by the solver.
fn conditional_table<T: Float>(
    table: [[u64; 2]; 2],
) -> Result<(Hypergeometric<f64>, f64, f64, f64), Error> {
    let [[a, b], [c, d]] = table;
    let total = table_total(table)?;
    table_count::<T>(total)
        .ok_or_else(|| invalid("table", "the total must be below 2^MANTISSA_DIGITS"))?;
    // All four cells and their margins are exactly representable after the total check.
    let convert = |n| table_count::<f64>(n).unwrap_or(f64::NAN);
    let distribution = Hypergeometric {
        r1: convert(a + b),
        r2: convert(c + d),
        c1: convert(a + c),
    };
    let low = (distribution.c1 - distribution.r2).max(0.0);
    let high = distribution.r1.min(distribution.c1);
    Ok((distribution, convert(a), low, high))
}

impl Hypergeometric<f64> {
    /// Increasing equation, evaluated with weights relative to a mode.
    fn equation(&self, theta: f64, a: f64, low: f64, high: f64, tail: Option<bool>) -> f64 {
        let (mut left, mut right) = (low, high);
        while left < right {
            let middle = left + libm::floor((right - left) * 0.5);
            if libm::log(self.ratio(middle, true)) + theta > 0.0 {
                left = middle + 1.0;
            } else {
                right = middle;
            }
        }
        let mode = left;
        let mut total = Sum::new();
        let mut selected = Sum::new();
        let mut add = |t: f64, weight| {
            total.add(weight);
            let value = match tail {
                None => t - a,
                Some(up) => f64::from((up && t >= a) || (!up && t <= a)),
            };
            selected.add(weight * value);
        };
        add(mode, 1.0);
        for up in [false, true] {
            let bound = if up { high } else { low };
            let (mut t, mut weight) = (mode, 1.0);
            while if up { t < bound } else { t > bound } {
                weight *= libm::exp(libm::log(self.ratio(t, up)) + if up { theta } else { -theta });
                t += if up { 1.0 } else { -1.0 };
                if weight < f64::MIN_POSITIVE {
                    break;
                }
                add(t, weight);
            }
        }
        selected.value() / total.value()
    }

    /// Bisect until the log odds endpoints are adjacent floats.
    fn solve(&self, a: f64, low: f64, high: f64, tail: Option<bool>, target: f64) -> f64 {
        // Covers every representable positive f64 odds ratio, including subnormals.
        let (mut left, mut right) = (-1024.0, 1024.0);
        loop {
            let middle = left * 0.5 + right * 0.5;
            if middle <= left || middle >= right {
                return libm::exp(middle);
            }
            let residual = self.equation(middle, a, low, high, tail) - target;
            if (residual < 0.0) == (tail == Some(false)) {
                right = middle;
            } else {
                left = middle;
            }
        }
    }
}

/// Sum table cells with overflow detection before computing margins.
fn table_total(table: [[u64; 2]; 2]) -> Result<u64, Error> {
    table.into_iter().flatten().try_fold(0_u64, |sum, cell| {
        sum.checked_add(cell)
            .ok_or_else(|| invalid("table", "the total overflows u64"))
    })
}
