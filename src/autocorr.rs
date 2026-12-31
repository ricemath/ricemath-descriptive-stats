//! Autocovariance, autocorrelation and the Ljung-Box statistic of a series.
//!
//! The specification is in `spec/autocorr.yaml` and the tests are in
//! `tests/autocorr.rs`.
//!
//! With the mean `m` of `x_0 .. x_(n-1)`, the autocovariance at lag `k` is
//! `c_k = (1 / d) sum_(t=0)^(n-k-1) (x_t - m)(x_(t+k) - m)`. The biased form divides by
//! `d = n`; the unbiased form divides by `d = n - k`. The autocorrelation is `r_k = c_k / c_0`
//! with the same form in numerator and denominator, so `r_0 = 1` exactly. The sums run in `f64`
//! and are rounded once to `T` (decision D45).
//!
//! Functions: [`autocovariance_biased`], [`autocovariance_unbiased`], [`autocorrelation_biased`],
//! [`autocorrelation_unbiased`], [`ljung_box`].

use crate::error::{Error, check_data, check_len, invalid, no_value, value};
use crate::float::Float;
use crate::support::count_of;

/// Checks the arguments, writes nothing. Returns the mean in `f64` and the length as a float.
fn prepare<T: Float>(data: &[T], max_lag: usize, out_len: usize) -> Result<(f64, f64), Error> {
    let n = check_data("data", data, 1)?.to_f64();
    if max_lag >= data.len() {
        return Err(invalid("max_lag", "must be below the length of data"));
    }
    let need = max_lag
        .checked_add(1)
        .ok_or_else(|| invalid("max_lag", "is too large"))?;
    check_len("out", out_len, need)?;
    let (lo, hi) = data
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
            (a.min(v.to_f64()), b.max(v.to_f64()))
        });
    if hi <= lo {
        return Err(no_value("the data are constant"));
    }
    let m0 = data.iter().map(|v| v.to_f64()).sum::<f64>() / n;
    let m = m0 + data.iter().map(|v| v.to_f64() - m0).sum::<f64>() / n;
    Ok((m, n))
}

/// The sum of the lagged products of the centred data, in `f64`.
fn lag_sum<T: Float>(data: &[T], m: f64, k: usize) -> f64 {
    data.iter()
        .zip(data.iter().skip(k))
        .map(|(a, b)| (a.to_f64() - m) * (b.to_f64() - m))
        .sum()
}

fn divisor(n_len: usize, k: usize, biased: bool, n: f64) -> f64 {
    if biased {
        n
    } else {
        count_of::<f64>(n_len - k).unwrap_or(f64::NAN)
    }
}

fn covariances<T: Float>(
    data: &[T],
    max_lag: usize,
    out: &mut [T],
    biased: bool,
    scale: bool,
) -> Result<(), Error> {
    let (m, n) = prepare(data, max_lag, out.len())?;
    let c0 = lag_sum(data, m, 0) / divisor(data.len(), 0, biased, n);
    if scale && c0 <= 0.0 {
        return Err(no_value("the variance is 0"));
    }
    for (k, slot) in out.iter_mut().take(max_lag + 1).enumerate() {
        let c = lag_sum(data, m, k) / divisor(data.len(), k, biased, n);
        *slot = value(T::from_f64(if scale { c / c0 } else { c }))?;
    }
    Ok(())
}

/// Measures how a series co-varies with its own past, dividing by `n`. Use it for the standard estimate of the autocovariance function.
/// `c_k = (1 / n) sum (x_t - m)(x_(t+k) - m)` for the lags `k = 0..=max_lag`, written to `out[k]`.
///
/// Units: the unit of `data` squared. `out` needs `max_lag + 1` elements. The biased form gives a
/// positive semidefinite sequence. Constant data have the value 0 at every lag but are an error,
/// see below.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (empty, NaN or infinite), `"max_lag"` (not below
/// the length of `data`) or a short `"out"`, checked in that order. Returns [`Error::NoValue`]
/// for constant data or a nonfinite result.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::autocorr::autocovariance_biased;
/// let mut out = [0.0_f64; 2];
/// autocovariance_biased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
/// assert_eq!(out, [1.25, 0.3125]);
/// ```
///
/// # See also
/// [`autocovariance_unbiased()`], [`autocorrelation_biased()`]; reading: [Autocovariance](https://en.wikipedia.org/wiki/Autocovariance).
///
/// # References
///
/// Method: `docs/methods/autocorr.md#autocovariance_biased`.
pub fn autocovariance_biased<T: Float>(
    data: &[T],
    max_lag: usize,
    out: &mut [T],
) -> Result<(), Error> {
    covariances(data, max_lag, out, true, false)
}

/// Measures how a series co-varies with its own past, dividing by `n - k`. Use it when the lag is small and a smaller bias matters more than a positive semidefinite result.
/// `c_k = (1 / (n - k)) sum (x_t - m)(x_(t+k) - m)` for the lags `k = 0..=max_lag`, written to `out[k]`.
///
/// Units: the unit of `data` squared. `out` needs `max_lag + 1` elements.
///
/// # Errors
///
/// As [`autocovariance_biased`].
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::autocorr::autocovariance_unbiased;
/// let mut out = [0.0_f64; 2];
/// autocovariance_unbiased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
/// assert_eq!(out, [1.25, 0.416_666_666_666_666_7]);
/// ```
///
/// # See also
/// [`autocovariance_biased()`], [`autocorrelation_unbiased()`]; reading: [Autocovariance](https://en.wikipedia.org/wiki/Autocovariance).
///
/// # References
///
/// Method: `docs/methods/autocorr.md#autocovariance_unbiased`.
pub fn autocovariance_unbiased<T: Float>(
    data: &[T],
    max_lag: usize,
    out: &mut [T],
) -> Result<(), Error> {
    covariances(data, max_lag, out, false, false)
}

/// Measures the correlation of a series with its own past, with the biased autocovariance. Use it for the usual autocorrelation function.
/// `r_k = c_k / c_0` with the biased `c_k` (divisor `n`), for `k = 0..=max_lag`, written to `out[k]`. `out[0]` is 1 and every `|r_k|` is at most 1.
///
/// The result has no unit. `out` needs `max_lag + 1` elements.
///
/// # Errors
///
/// As [`autocovariance_biased`]; constant data (variance 0) give [`Error::NoValue`].
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::autocorr::autocorrelation_biased;
/// let mut out = [0.0_f64; 2];
/// autocorrelation_biased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
/// assert_eq!(out, [1.0, 0.25]);
/// ```
///
/// # See also
/// [`autocorrelation_unbiased()`], [`ljung_box()`]; reading: [Autocorrelation](https://en.wikipedia.org/wiki/Autocorrelation).
///
/// # References
///
/// Method: `docs/methods/autocorr.md#autocorrelation_biased`.
pub fn autocorrelation_biased<T: Float>(
    data: &[T],
    max_lag: usize,
    out: &mut [T],
) -> Result<(), Error> {
    covariances(data, max_lag, out, true, true)
}

/// Measures the correlation of a series with its own past, with the unbiased autocovariance. Use it when the lag is a large share of the length and the shrinking of the biased form matters.
/// `r_k = c_k / c_0` with the unbiased `c_k` (divisor `n - k`), for `k = 0..=max_lag`, written to `out[k]`. `out[0]` is 1; `|r_k|` can exceed 1 at large lags.
///
/// The result has no unit. `out` needs `max_lag + 1` elements.
///
/// # Errors
///
/// As [`autocovariance_biased`]; constant data (variance 0) give [`Error::NoValue`].
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::autocorr::autocorrelation_unbiased;
/// let mut out = [0.0_f64; 2];
/// autocorrelation_unbiased(&[1.0_f64, 2.0, 3.0, 4.0], 1, &mut out).unwrap();
/// assert!((out[1] - 1.0 / 3.0).abs() < 1e-15);
/// ```
///
/// # See also
/// [`autocorrelation_biased()`], [`autocovariance_unbiased()`]; reading: [Autocorrelation](https://en.wikipedia.org/wiki/Autocorrelation).
///
/// # References
///
/// Method: `docs/methods/autocorr.md#autocorrelation_unbiased`.
pub fn autocorrelation_unbiased<T: Float>(
    data: &[T],
    max_lag: usize,
    out: &mut [T],
) -> Result<(), Error> {
    covariances(data, max_lag, out, false, true)
}

/// Tests whether a series has autocorrelation up to a lag, with the statistic of Ljung and Box. Use it to check that residuals look like white noise.
/// `Q = n (n + 2) sum_(k=1)^(h) r_k^2 / (n - k)` with the biased autocorrelation `r_k` and `h = max_lag`.
///
/// The result has no unit. Under the hypothesis of no autocorrelation `Q` follows a chi-square
/// distribution with `h` degrees of freedom (the p-value is not computed here). The data are not changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (empty, NaN or infinite) or `"max_lag"` (0, or not
/// below the length of `data`). Returns [`Error::NoValue`] for constant data.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::autocorr::ljung_box;
/// let q = ljung_box(&[1.0_f64, 2.0, 3.0, 4.0], 1).unwrap();
/// // n = 4, r_1 = 1/4: Q = 4 * 6 * (1/16) / 3 = 0.5.
/// assert!((q - 0.5).abs() < 1e-15);
/// ```
///
/// # See also
/// [`autocorrelation_biased()`]; reading: [Ljung-Box test](https://en.wikipedia.org/wiki/Ljung%E2%80%93Box_test).
///
/// # References
///
/// Method: `docs/methods/autocorr.md#ljung_box`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 6.4.4.8.1; taken from another text; the work itself was not read.
/// - Ljung, G. M. (1978), On a measure of lack of fit in time series models; locator: missing; not read.
pub fn ljung_box<T: Float>(data: &[T], max_lag: usize) -> Result<T, Error> {
    if max_lag == 0 {
        check_data("data", data, 1)?;
        return Err(invalid("max_lag", "must be at least 1"));
    }
    let need = max_lag
        .checked_add(1)
        .ok_or_else(|| invalid("max_lag", "is too large"))?;
    let (m, n) = prepare(data, max_lag, need)?;
    let c0 = lag_sum(data, m, 0);
    if c0 <= 0.0 {
        return Err(no_value("the variance is 0"));
    }
    let mut q = 0.0_f64;
    for k in 1..=max_lag {
        let r = lag_sum(data, m, k) / c0;
        q += r * r / (n - count_of::<f64>(k).unwrap_or(f64::NAN));
    }
    value(T::from_f64(n * (n + 2.0) * q))
}

#[rustfmt::skip]
#[path = "generated/autocorr.rs"]
mod forms;
pub use forms::*;
