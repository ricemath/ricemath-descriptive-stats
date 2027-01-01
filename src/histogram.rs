//! Histograms, bin-width rules and Gaussian kernel density estimates.
//!
//! The specification is in `spec/histogram.yaml` and the tests are in
//! `tests/histogram.rs`.
//!
//! Bin rule (every function here): bin `i` of the edges `e_0 < e_1 < ... < e_m` is the
//! half-open interval `[e_i, e_(i+1))`, except the last bin, which is closed: `[e_(m-1), e_m]`.
//! A value on an inner edge belongs to the bin on the right of the edge; a value equal to the
//! last edge belongs to the last bin. A value below `e_0` or above `e_m` is not counted.
//!
//! Number type: sums, bin positions and exponentials are computed in `f64` and rounded once to
//! `T` (decision D45); counts are exact `usize` values. The functions do not allocate: the
//! caller gives the output slices.
//!
//! Functions (signatures in `spec/histogram.yaml`): [`histogram_counts`], [`histogram_density`],
//! [`histogram_equal_counts`], [`histogram_equal_density`], [`histogram_weighted`],
//! [`histogram_weighted_density`], [`bin_width_sturges`], [`bin_width_scott`],
//! [`bin_width_freedman_diaconis`], [`bandwidth_scott`], [`bandwidth_silverman`],
//! [`kde_gaussian`], [`kde_gaussian_cdf`].

use crate::error::{Error, check_data, check_len, invalid, no_value, value};
use crate::float::Float;
use crate::quantile::iqr;
use crate::support::count_of;
use crate::types::QuantileType;

fn num(n: usize) -> f64 {
    count_of::<f64>(n).unwrap_or(f64::NAN)
}

/// Checks the edges (finite, strictly increasing, at least two) and returns the bin count.
fn check_edges<T: Float>(edges: &[T]) -> Result<usize, Error> {
    check_data("edges", edges, 2)?;
    if !edges.windows(2).all(|w| matches!(w, [a, b] if a < b)) {
        return Err(invalid("edges", "must increase strictly"));
    }
    Ok(edges.len() - 1)
}

/// Checks lower and upper limits and the bin count of equal bins; returns the width of the range.
fn check_equal<T: Float>(lo: T, hi: T, bins: usize) -> Result<(), Error> {
    if !lo.is_finite() {
        return Err(invalid("lo", "must be finite"));
    }
    if !hi.is_finite() || hi <= lo || !(hi.to_f64() - lo.to_f64()).is_finite() {
        return Err(invalid("hi", "must be finite and above lo"));
    }
    if bins == 0 || count_of::<f64>(bins).is_none() {
        return Err(invalid("bins", "must be at least 1"));
    }
    Ok(())
}

/// The bin of `x` for `bins` bins with edge function `edge` (see the module rule), if any.
fn bin_of(edge: &dyn Fn(usize) -> f64, bins: usize, x: f64) -> Option<usize> {
    if x < edge(0) || x > edge(bins) {
        return None;
    }
    let (mut low, mut high) = (0_usize, bins);
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if edge(mid) <= x {
            low = mid;
        } else {
            high = mid;
        }
    }
    Some(low)
}

/// Calls `add(bin, index)` for every data value inside the edges.
fn visit<T: Float>(
    data: &[T],
    edge: &dyn Fn(usize) -> f64,
    bins: usize,
    mut add: impl FnMut(usize, usize),
) {
    for (i, v) in data.iter().enumerate() {
        if let Some(b) = bin_of(edge, bins, v.to_f64()) {
            add(b, i);
        }
    }
}

fn count_into<T: Float>(
    data: &[T],
    edge: &dyn Fn(usize) -> f64,
    bins: usize,
    counts: &mut [usize],
) -> Result<usize, Error> {
    check_data("data", data, 1)?;
    check_len("counts", counts.len(), bins)?;
    let used = counts.get_mut(..bins).unwrap_or_default();
    used.fill(0);
    let mut inside = 0_usize;
    visit(data, edge, bins, |b, _| {
        if let Some(c) = used.get_mut(b) {
            *c += 1;
        }
        inside += 1;
    });
    Ok(inside)
}

fn density_from_counts<T: Float>(
    counts: &[usize],
    inside: usize,
    edge: &dyn Fn(usize) -> f64,
    density: &mut [T],
) -> Result<(), Error> {
    if inside == 0 {
        return Err(no_value("no data value lies inside the edges"));
    }
    let total = num(inside);
    for (i, (d, &c)) in density.iter_mut().zip(counts).enumerate() {
        let width = edge(i + 1) - edge(i);
        *d = T::from_f64(num(c) / (total * width));
        if !d.is_finite() {
            return Err(no_value("a density is not a finite value of the type"));
        }
    }
    Ok(())
}

/// Counts the data values in each bin of given edges. Use it to see how data spread over chosen intervals.
/// Bin `i` is `[edges[i], edges[i + 1])`; the last bin also holds its upper edge.
///
/// Writes `edges.len() - 1` counts to the start of `counts` and returns the number of values
/// that lie inside the edges. Values outside the edges are not counted. Units: the counts
/// have no unit; `data` and `edges` share one unit.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (empty, NaN or infinite), `"edges"` (fewer than
/// two, not finite, not strictly increasing) or a short `"counts"`, checked in that order.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::histogram_counts;
/// let mut counts = [0_usize; 2];
/// let inside = histogram_counts(&[0.5_f64, 1.0, 2.0, 9.0], &[0.0, 1.0, 2.0], &mut counts).unwrap();
/// assert_eq!((inside, counts), (3, [1, 2]));
/// ```
///
/// # See also
/// [`histogram_density()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # References
///
/// Method: `docs/methods/histogram.md#histogram_counts`.
pub fn histogram_counts<T: Float>(
    data: &[T],
    edges: &[T],
    counts: &mut [usize],
) -> Result<usize, Error> {
    check_data("data", data, 1)?;
    let bins = check_edges(edges)?;
    let edge = |i: usize| edges.get(i).map_or(f64::NAN, |e| e.to_f64());
    count_into(data, &edge, bins, counts)
}

/// Estimates a probability density in each bin of given edges. Use it to compare data with a density curve.
/// Density `i` is `count_i / (m (e_(i+1) - e_i))`, with `m` the number of values inside the edges.
///
/// The density integrates to 1 over the edges. Bin rule: see [`histogram_counts`]. Units: one
/// over the unit of `data`. `counts` is work memory of `edges.len() - 1` elements.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"`, `"edges"`, a short `"counts"` or a short
/// `"density"`, checked in that order. Returns [`Error::NoValue`] when no value lies inside the edges.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::histogram_density;
/// let (mut counts, mut density) = ([0_usize; 2], [0.0_f64; 2]);
/// histogram_density(&[0.5_f64, 1.5, 1.5, 1.75], &[0.0, 1.0, 3.0], &mut counts, &mut density).unwrap();
/// assert_eq!(density, [0.25, 0.375]);
/// ```
///
/// # See also
/// [`histogram_counts()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # References
///
/// Method: `docs/methods/histogram.md#histogram_density`.
pub fn histogram_density<T: Float>(
    data: &[T],
    edges: &[T],
    counts: &mut [usize],
    density: &mut [T],
) -> Result<(), Error> {
    check_data("data", data, 1)?;
    let bins = check_edges(edges)?;
    check_len("counts", counts.len(), bins)?;
    check_len("density", density.len(), bins)?;
    let edge = |i: usize| edges.get(i).map_or(f64::NAN, |e| e.to_f64());
    let inside = count_into(data, &edge, bins, counts)?;
    density_from_counts(
        counts.get(..bins).unwrap_or_default(),
        inside,
        &edge,
        density.get_mut(..bins).unwrap_or_default(),
    )
}

/// Counts the data values in equal-width bins. Use it for a quick histogram of a known range.
/// The edges are `lo + (hi - lo) i / bins`, `i = 0..=bins`; the bin rule is that of [`histogram_counts`].
///
/// Writes `bins` counts to the start of `counts` and returns the number of values inside
/// `[lo, hi]`. Units: `lo`, `hi` and `data` share one unit.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"`, `"lo"` (not finite), `"hi"` (not finite or not
/// above `lo`), `"bins"` (zero) or a short `"counts"`, checked in that order.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::histogram_equal_counts;
/// let mut counts = [0_usize; 4];
/// histogram_equal_counts(&[0.0_f64, 1.0, 1.5, 3.0, 4.0], 0.0, 4.0, 4, &mut counts).unwrap();
/// assert_eq!(counts, [1, 2, 0, 2]);
/// ```
///
/// # See also
/// [`histogram_equal_density()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # References
///
/// Method: `docs/methods/histogram.md#histogram_equal_counts`.
pub fn histogram_equal_counts<T: Float>(
    data: &[T],
    lo: T,
    hi: T,
    bins: usize,
    counts: &mut [usize],
) -> Result<usize, Error> {
    check_data("data", data, 1)?;
    check_equal(lo, hi, bins)?;
    let edge = equal_edge(lo.to_f64(), hi.to_f64(), bins);
    count_into(data, &edge, bins, counts)
}

fn equal_edge(lo: f64, hi: f64, bins: usize) -> impl Fn(usize) -> f64 {
    move |i: usize| {
        if i >= bins {
            hi
        } else {
            lo + (hi - lo) * num(i) / num(bins)
        }
    }
}

/// Estimates a probability density in equal-width bins. Use it to plot a density from a known range.
/// Density `i` is `count_i / (m w)`, with `w = (hi - lo) / bins` and `m` the number of values in `[lo, hi]`.
///
/// The density integrates to 1 over `[lo, hi]`. Bin rule: see [`histogram_counts`]. Units:
/// one over the unit of `data`. `counts` is work memory of `bins` elements.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] as [`histogram_equal_counts`] and for a short `"density"`.
/// Returns [`Error::NoValue`] when no value lies in `[lo, hi]`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::histogram_equal_density;
/// let (mut counts, mut density) = ([0_usize; 2], [0.0_f64; 2]);
/// histogram_equal_density(&[0.5_f64, 1.5, 1.75, 1.9], 0.0, 2.0, 2, &mut counts, &mut density).unwrap();
/// assert_eq!(density, [0.25, 0.75]);
/// ```
///
/// # See also
/// [`histogram_equal_counts()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # References
///
/// Method: `docs/methods/histogram.md#histogram_equal_density`.
pub fn histogram_equal_density<T: Float>(
    data: &[T],
    lo: T,
    hi: T,
    bins: usize,
    counts: &mut [usize],
    density: &mut [T],
) -> Result<(), Error> {
    check_data("data", data, 1)?;
    check_equal(lo, hi, bins)?;
    check_len("counts", counts.len(), bins)?;
    check_len("density", density.len(), bins)?;
    let edge = equal_edge(lo.to_f64(), hi.to_f64(), bins);
    let inside = count_into(data, &edge, bins, counts)?;
    density_from_counts(
        counts.get(..bins).unwrap_or_default(),
        inside,
        &edge,
        density.get_mut(..bins).unwrap_or_default(),
    )
}

fn check_weights<T: Float>(data: &[T], weights: &[T]) -> Result<(), Error> {
    check_data("weights", weights, 1)?;
    if weights.len() != data.len() {
        return Err(invalid("weights", "must have the length of data"));
    }
    if weights.iter().any(|&w| w < T::ZERO) {
        return Err(invalid("weights", "must not be negative"));
    }
    Ok(())
}

fn weigh_into<T: Float>(
    data: &[T],
    weights: &[T],
    edge: &dyn Fn(usize) -> f64,
    bins: usize,
    sums: &mut [T],
) -> f64 {
    let used = sums.get_mut(..bins).unwrap_or_default();
    used.fill(T::ZERO);
    let mut total = 0.0_f64;
    visit(data, edge, bins, |b, i| {
        let w = weights.get(i).copied().unwrap_or(T::ZERO);
        if let Some(s) = used.get_mut(b) {
            *s = *s + w;
        }
        total += w.to_f64();
    });
    total
}

/// Adds up the weights of the data values in each bin of given edges. Use it for weighted data or frequencies.
/// `sums[i]` is the sum of `weights[j]` over the values `data[j]` in bin `i` (bin rule: see [`histogram_counts`]).
///
/// Returns the total weight inside the edges. Units: the unit of the weights. A weight of 0 adds nothing.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"`, `"weights"` (not finite, negative, or a
/// different length), `"edges"` or a short `"sums"`, checked in that order.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::histogram_weighted;
/// let mut sums = [0.0_f64; 2];
/// let total = histogram_weighted(&[0.5_f64, 1.5], &[2.0, 3.0], &[0.0, 1.0, 2.0], &mut sums).unwrap();
/// assert_eq!((total, sums), (5.0, [2.0, 3.0]));
/// ```
///
/// # See also
/// [`histogram_weighted_density()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # References
///
/// Method: `docs/methods/histogram.md#histogram_weighted`.
pub fn histogram_weighted<T: Float>(
    data: &[T],
    weights: &[T],
    edges: &[T],
    sums: &mut [T],
) -> Result<T, Error> {
    check_data("data", data, 1)?;
    check_weights(data, weights)?;
    let bins = check_edges(edges)?;
    check_len("sums", sums.len(), bins)?;
    let edge = |i: usize| edges.get(i).map_or(f64::NAN, |e| e.to_f64());
    value(T::from_f64(weigh_into(data, weights, &edge, bins, sums)))
}

/// Estimates a probability density from weighted data in given bins. Use it when values carry frequencies.
/// Density `i` is `sums_i / (W (e_(i+1) - e_i))`, with `W` the total weight inside the edges.
///
/// The density integrates to 1 over the edges. Units: one over the unit of `data`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] as [`histogram_weighted`] and for a short `"density"`.
/// Returns [`Error::NoValue`] when the weight inside the edges is 0.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::histogram_weighted_density;
/// let mut density = [0.0_f64; 2];
/// histogram_weighted_density(&[0.5_f64, 1.5], &[1.0, 3.0], &[0.0, 1.0, 2.0], &mut density).unwrap();
/// assert_eq!(density, [0.25, 0.75]);
/// ```
///
/// # See also
/// [`histogram_weighted()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram).
///
/// # References
///
/// Method: `docs/methods/histogram.md#histogram_weighted_density`.
pub fn histogram_weighted_density<T: Float>(
    data: &[T],
    weights: &[T],
    edges: &[T],
    density: &mut [T],
) -> Result<(), Error> {
    check_data("data", data, 1)?;
    check_weights(data, weights)?;
    let bins = check_edges(edges)?;
    check_len("density", density.len(), bins)?;
    let edge = |i: usize| edges.get(i).map_or(f64::NAN, |e| e.to_f64());
    let used = density.get_mut(..bins).unwrap_or_default();
    let total = weigh_into(data, weights, &edge, bins, used);
    if total <= 0.0 || !total.is_finite() {
        return Err(no_value("the weight inside the edges is not positive"));
    }
    for (i, d) in used.iter_mut().enumerate() {
        *d = T::from_f64(d.to_f64() / (total * (edge(i + 1) - edge(i))));
    }
    Ok(())
}

fn std_dev<T: Float>(data: &[T]) -> Result<(f64, f64), Error> {
    check_data("data", data, 2)?;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut sum = 0.0_f64;
    for v in data {
        let x = v.to_f64();
        lo = lo.min(x);
        hi = hi.max(x);
        sum += x;
    }
    if lo >= hi {
        return Err(no_value("the data are constant"));
    }
    let n = num(data.len());
    let m0 = sum / n;
    let m = m0 + data.iter().map(|v| v.to_f64() - m0).sum::<f64>() / n;
    let ss: f64 = data
        .iter()
        .map(|v| (v.to_f64() - m) * (v.to_f64() - m))
        .sum();
    Ok((libm::sqrt(ss / (n - 1.0)), n))
}

/// Chooses a bin width from the number of values by the rule of Sturges. Use it for a first look at roughly normal data.
/// Width `= (max - min) / k`, with `k = ceil(log2 n) + 1` bins.
///
/// Units: the unit of `data`. Does not change `data`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (empty, NaN or infinite) and [`Error::NoValue`]
/// when all values are equal (the width would be 0).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::bin_width_sturges;
/// // n = 8 gives k = 4 bins over a range of 7.
/// assert_eq!(bin_width_sturges(&[0.0_f64, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]).unwrap(), 1.75);
/// ```
///
/// # See also
/// [`bin_width_scott()`], [`bin_width_freedman_diaconis()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram#Sturges's_formula).
///
/// # References
///
/// Method: `docs/methods/histogram.md#bin_width_sturges`.
pub fn bin_width_sturges<T: Float>(data: &[T]) -> Result<T, Error> {
    check_data("data", data, 1)?;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for v in data {
        lo = lo.min(v.to_f64());
        hi = hi.max(v.to_f64());
    }
    if hi <= lo {
        return Err(no_value("the data are constant"));
    }
    let k = num(data.len().next_power_of_two().trailing_zeros() as usize) + 1.0;
    value(T::from_f64((hi - lo) / k))
}

/// Chooses a bin width from the spread by the rule of Scott. Use it for smooth, roughly normal data.
/// Width `= (24 sqrt(pi))^(1/3) s n^(-1/3)`, the width that minimises the integrated squared error for a normal density with standard deviation `s`.
///
/// `s` is the sample standard deviation (divisor `n - 1`). Units: the unit of `data`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (fewer than 2 values, NaN or infinite) and
/// [`Error::NoValue`] when all values are equal.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::bin_width_scott;
/// let w = bin_width_scott(&[1.0_f64, 2.0, 3.0, 4.0, 5.0]).unwrap();
/// assert!(w > 2.0 && w < 4.0);
/// ```
///
/// # See also
/// [`bin_width_sturges()`], [`bin_width_freedman_diaconis()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram#Scott's_normal_reference_rule).
///
/// # References
///
/// Method: `docs/methods/histogram.md#bin_width_scott`.
pub fn bin_width_scott<T: Float>(data: &[T]) -> Result<T, Error> {
    let (s, n) = std_dev(data)?;
    let c = libm::cbrt(24.0 * libm::sqrt(core::f64::consts::PI));
    value(T::from_f64(c * s / libm::cbrt(n)))
}

/// Chooses a bin width from the interquartile range by the rule of Freedman and Diaconis. Use it when outliers may be present.
/// Width `= 2 IQR n^(-1/3)`, with the IQR of type 7 (see [`crate::quantile::iqr`]).
///
/// Sorts `data` in place. Units: the unit of `data`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (fewer than 2 values, NaN or infinite) and
/// [`Error::NoValue`] when the IQR is 0.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::bin_width_freedman_diaconis;
/// let mut d = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
/// // IQR 3.5, n = 8: 2 * 3.5 / 2 = 3.5.
/// assert_eq!(bin_width_freedman_diaconis(&mut d).unwrap(), 3.5);
/// ```
///
/// # See also
/// [`bin_width_sturges()`], [`bin_width_scott()`]; reading: [Histogram](https://en.wikipedia.org/wiki/Histogram#Freedman%E2%80%93Diaconis'_rule).
///
/// # References
///
/// Method: `docs/methods/histogram.md#bin_width_freedman_diaconis`.
pub fn bin_width_freedman_diaconis<T: Float>(data: &mut [T]) -> Result<T, Error> {
    let n = check_data("data", data, 2)?.to_f64();
    let q = iqr(data, QuantileType::Type7)?.to_f64();
    if q <= 0.0 {
        return Err(no_value("the interquartile range is 0"));
    }
    value(T::from_f64(2.0 * q / libm::cbrt(n)))
}

/// Chooses a kernel bandwidth by the rule of Scott. Use it as the default smoothing for a Gaussian density estimate.
/// `h = s n^(-1/5)`, with `s` the sample standard deviation (divisor `n - 1`).
///
/// Units: the unit of `data`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (fewer than 2 values, NaN or infinite) and
/// [`Error::NoValue`] when all values are equal.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::bandwidth_scott;
/// let h = bandwidth_scott(&[1.0_f64, 2.0, 3.0, 4.0, 5.0]).unwrap();
/// assert!(h > 0.0 && h < 2.0);
/// ```
///
/// # See also
/// [`bandwidth_silverman()`], [`kde_gaussian()`]; reading: [Kernel density estimation](https://en.wikipedia.org/wiki/Kernel_density_estimation#A_rule-of-thumb_bandwidth_estimator).
///
/// # References
///
/// Method: `docs/methods/histogram.md#bandwidth_scott`.
pub fn bandwidth_scott<T: Float>(data: &[T]) -> Result<T, Error> {
    let (s, n) = std_dev(data)?;
    value(T::from_f64(s * libm::pow(n, -0.2)))
}

/// Chooses a kernel bandwidth by the normal-reference rule of Silverman. Use it for smooth, roughly normal data.
/// `h = (4 / 3)^(1/5) s n^(-1/5)`, the bandwidth that minimises the asymptotic integrated squared error for a normal density with standard deviation `s` (the sample standard deviation, divisor `n - 1`).
///
/// Units: the unit of `data`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (fewer than 2 values, NaN or infinite) and
/// [`Error::NoValue`] when all values are equal.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::{bandwidth_scott, bandwidth_silverman};
/// let d = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
/// assert!(bandwidth_silverman(&d).unwrap() > bandwidth_scott(&d).unwrap());
/// ```
///
/// # See also
/// [`bandwidth_scott()`], [`kde_gaussian()`]; reading: [Kernel density estimation](https://en.wikipedia.org/wiki/Kernel_density_estimation#A_rule-of-thumb_bandwidth_estimator).
///
/// # References
///
/// Method: `docs/methods/histogram.md#bandwidth_silverman`.
pub fn bandwidth_silverman<T: Float>(data: &[T]) -> Result<T, Error> {
    let (s, n) = std_dev(data)?;
    value(T::from_f64(
        libm::pow(4.0 / 3.0, 0.2) * s * libm::pow(n, -0.2),
    ))
}

fn check_kde<T: Float>(data: &[T], bandwidth: T, at: T) -> Result<f64, Error> {
    let n = check_data("data", data, 1)?.to_f64();
    if !(bandwidth.is_finite() && bandwidth > T::ZERO) {
        return Err(invalid("bandwidth", "must be finite and above 0"));
    }
    if !at.is_finite() {
        return Err(invalid("at", "must be finite"));
    }
    Ok(n)
}

/// Estimates a probability density at one point with a Gaussian kernel. Use it for a smooth density curve of data.
/// `f(at) = 1 / (n h sqrt(2 pi)) * sum_i exp(-((at - x_i) / h)^2 / 2)`.
///
/// Units: one over the unit of `data`; `bandwidth` and `at` are in the unit of `data`.
/// The estimate integrates to 1 over the real line.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (empty, NaN or infinite), `"bandwidth"` (not
/// finite or not above 0) or `"at"` (not finite), checked in that order. Returns
/// [`Error::NoValue`] when the result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::kde_gaussian;
/// let f = kde_gaussian(&[0.0_f64], 1.0, 0.0).unwrap();
/// assert!((f - 0.398_942_280_401_432_7).abs() < 1e-15);
/// ```
///
/// # See also
/// [`kde_gaussian_cdf()`], [`bandwidth_scott()`]; reading: [Kernel density estimation](https://en.wikipedia.org/wiki/Kernel_density_estimation).
///
/// # References
///
/// Method: `docs/methods/histogram.md#kde_gaussian`.
pub fn kde_gaussian<T: Float>(data: &[T], bandwidth: T, at: T) -> Result<T, Error> {
    let n = check_kde(data, bandwidth, at)?;
    let (h, a) = (bandwidth.to_f64(), at.to_f64());
    let sum: f64 = data
        .iter()
        .map(|v| {
            let z = (a - v.to_f64()) / h;
            libm::exp(-0.5 * z * z)
        })
        .sum();
    value(T::from_f64(
        sum / (n * h * libm::sqrt(2.0 * core::f64::consts::PI)),
    ))
}

/// Estimates the cumulative distribution at one point with a Gaussian kernel. Use it for the share of data below a value, smoothed.
/// `F(at) = (1 / n) sum_i Phi((at - x_i) / h)`, with `Phi` the standard normal distribution function.
///
/// The result has no unit and lies in `[0, 1]`; it is the integral of [`kde_gaussian`] up to `at`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for `"data"` (empty, NaN or infinite), `"bandwidth"` (not
/// finite or not above 0) or `"at"` (not finite), checked in that order.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::histogram::kde_gaussian_cdf;
/// assert_eq!(kde_gaussian_cdf(&[0.0_f64], 1.0, 0.0).unwrap(), 0.5);
/// ```
///
/// # See also
/// [`kde_gaussian()`], [`bandwidth_silverman()`]; reading: [Kernel density estimation](https://en.wikipedia.org/wiki/Kernel_density_estimation).
///
/// # References
///
/// Method: `docs/methods/histogram.md#kde_gaussian_cdf`.
pub fn kde_gaussian_cdf<T: Float>(data: &[T], bandwidth: T, at: T) -> Result<T, Error> {
    let n = check_kde(data, bandwidth, at)?;
    let (h, a) = (bandwidth.to_f64(), at.to_f64());
    let sum: f64 = data
        .iter()
        .map(|v| 0.5 * libm::erfc(-(a - v.to_f64()) / h / core::f64::consts::SQRT_2))
        .sum();
    value(T::from_f64((sum / n).clamp(0.0, 1.0)))
}

#[rustfmt::skip]
#[path = "generated/histogram.rs"]
mod forms;
pub use forms::*;
