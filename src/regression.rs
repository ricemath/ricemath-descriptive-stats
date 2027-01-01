//! Linear regression: simple, weighted and through the origin; confidence and prediction bands;
//! polynomial and multiple regression by Householder QR; the Theil-Sen line.
//!
//! The equations are derived from the definition of least
//! squares (minimise the sum of squared residuals); no source text was read. Simple fits use
//! the centred two-pass sums (design points C4 and C6). Polynomial and multiple fits factor the
//! design matrix with Householder reflections and never form the normal equations. The caller
//! gives the work memory; nothing is allocated. Student t values come from the regularised
//! incomplete beta function of the t distribution (crate-private).
//!
//! Units: `y`, a slope times `x`, an intercept, a band and a residual standard deviation are in
//! the unit of `y`; a slope and its standard error are in the unit of `y` per unit of `x`; a
//! covariance is in `y` squared per unit of `x`; `r_squared`, `t_slope` and `p_slope` have no
//! unit.

use crate::Error;
use crate::error::{check_data, check_len, invalid, no_value, value};
use crate::float::Float;
use crate::order::median;
use crate::support::{Sum, count_of, midpoint, normal_sf};

/// A line `y = intercept + slope x` with its statistics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineFit<T> {
    /// The slope (unit of `y` per unit of `x`).
    pub slope: T,
    /// The value of the line at `x = 0` (unit of `y`).
    pub intercept: T,
    /// Standard error of the slope.
    pub slope_se: T,
    /// Standard error of the intercept (unit of `y`).
    pub intercept_se: T,
    /// Covariance of the estimated slope and intercept.
    pub covariance: T,
    /// Coefficient of determination `1 - SSR / SST` (no unit).
    pub r_squared: T,
    /// Residual standard deviation `sqrt(SSR / df)` (unit of `y`).
    pub residual_sd: T,
    /// The slope divided by its standard error (infinite when the fit is exact).
    pub t_slope: T,
    /// Two-sided p-value of the slope against zero, Student t with `df` degrees of freedom.
    pub p_slope: T,
    /// Residual degrees of freedom.
    pub df: T,
}

/// A line `y = slope x` through the origin with its statistics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OriginFit<T> {
    /// The slope.
    pub slope: T,
    /// Standard error of the slope.
    pub slope_se: T,
    /// Uncentred `1 - SSR / sum y^2` (no unit).
    pub r_squared: T,
    /// Residual standard deviation `sqrt(SSR / (n - 1))`.
    pub residual_sd: T,
    /// The slope divided by its standard error.
    pub t_slope: T,
    /// Two-sided p-value of the slope against zero.
    pub p_slope: T,
    /// Residual degrees of freedom, `n - 1`.
    pub df: T,
}

/// Confidence and prediction band of a fitted line at one `x`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band<T> {
    /// The fitted value at `at`.
    pub estimate: T,
    /// Lower end of the confidence band of the mean line.
    pub conf_lower: T,
    /// Upper end of the confidence band of the mean line.
    pub conf_upper: T,
    /// Lower end of the prediction band of one new observation.
    pub pred_lower: T,
    /// Upper end of the prediction band of one new observation.
    pub pred_upper: T,
}

/// Summary of a polynomial or multiple fit (the coefficients go to the caller's slices).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FitSummary<T> {
    /// `1 - SSR / SST` with the centred `SST`; meaningful when the model has a constant term.
    pub r_squared: T,
    /// `sqrt(SSR / df)`.
    pub residual_sd: T,
    /// Residual degrees of freedom `n - p`.
    pub df: T,
}

/// The Theil-Sen line: median of the pair slopes and a range for the slope.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TheilSen<T> {
    /// Median of the slopes of all pairs with different `x`.
    pub slope: T,
    /// Median of `y - slope x`.
    pub intercept: T,
    /// Lower end of the range of the slope.
    pub slope_lower: T,
    /// Upper end of the range of the slope.
    pub slope_upper: T,
}

fn at<T: Float>(s: &[T], i: usize) -> T {
    s.get(i).copied().unwrap_or(T::NAN)
}

/// `a > b`, false when either is NaN (written as a function so a negation is clear).
fn gt<T: Float>(a: T, b: T) -> bool {
    a > b
}

fn put<T: Float>(s: &mut [T], i: usize, v: T) {
    if let Some(e) = s.get_mut(i) {
        *e = v;
    }
}

fn count<T: Float>(n: usize) -> Result<T, Error> {
    count_of(n).ok_or_else(|| invalid("data", "has too many values for this type"))
}

// ---------------------------------------------------------------------------------------
// Student t and normal quantiles (crate-private)
// ---------------------------------------------------------------------------------------

/// The `k`-th coefficient of the continued fraction of the regularised incomplete beta function.
fn cf_coefficient<T: Float>(a: T, b: T, x: T, k: usize) -> T {
    let m = count_of::<T>(k / 2).unwrap_or(T::NAN);
    if k % 2 == 0 {
        m * (b - m) * x / ((a + m + m - T::ONE) * (a + m + m))
    } else {
        -((a + m) * (a + b + m) * x) / ((a + m + m) * (a + m + m + T::ONE))
    }
}

fn cf_eval<T: Float>(a: T, b: T, x: T, terms: usize) -> T {
    let mut g = T::ONE;
    for k in (1..=terms).rev() {
        g = T::ONE + cf_coefficient(a, b, x, k) / g;
    }
    T::ONE / g
}

/// `1 / (1 + d1 / (1 + d2 / ...))`, with the number of terms doubled until the value is stable.
fn cf_value<T: Float>(a: T, b: T, x: T) -> T {
    let mut terms = 16;
    let mut prev = cf_eval(a, b, x, terms);
    while terms < 16384 {
        terms *= 2;
        let cur = cf_eval(a, b, x, terms);
        let settled = (cur - prev).abs() <= T::from_f64(4.0) * T::EPSILON * cur.abs();
        prev = cur;
        if settled {
            break;
        }
    }
    prev
}

/// The regularised incomplete beta function `I_x(a, b)`; `xc = 1 - x` is given separately so
/// that a small `xc` keeps its digits.
pub(crate) fn inc_beta<T: Float>(a: T, b: T, x: T, xc: T) -> T {
    if x <= T::ZERO {
        return T::ZERO;
    }
    if xc <= T::ZERO {
        return T::ONE;
    }
    let front =
        (((a + b).ln_gamma() - a.ln_gamma() - b.ln_gamma()) + a * x.ln() + b * xc.ln()).exp();
    if x < (a + T::ONE) / (a + b + T::TWO) {
        front / a * cf_value(a, b, x)
    } else {
        T::ONE - front / b * cf_value(b, a, xc)
    }
}

/// Two-sided tail probability `P(|T| >= |t|)` of Student's t with `df` degrees of freedom.
pub(crate) fn student_two_sided_p<T: Float>(t: T, df: T) -> T {
    let t2 = t * t;
    if t2 == T::ZERO {
        return T::ONE;
    }
    if !t2.is_finite() {
        return T::ZERO;
    }
    let s = df + t2;
    inc_beta(df * T::HALF, T::HALF, df / s, t2 / s)
}

/// Bisection for the `u` where the decreasing `f` crosses `target`.
fn solve_decreasing<T: Float>(f: impl Fn(T) -> T, target: T) -> T {
    let (mut lo, mut hi) = (T::ZERO, T::ONE);
    for _ in 0..1100 {
        if f(hi) < target {
            break;
        }
        lo = hi;
        hi = hi * T::TWO;
    }
    for _ in 0..200 {
        let mid = midpoint(lo, hi);
        if mid <= lo || mid >= hi {
            break;
        }
        if f(mid) < target {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    midpoint(lo, hi)
}

/// The `t` with `P(|T| >= t) = alpha` for `alpha = 1 - level`.
pub(crate) fn student_quantile<T: Float>(df: T, level: T) -> T {
    solve_decreasing(|t| student_two_sided_p(t, df), T::ONE - level)
}

/// The `z` with `P(|Z| >= z) = 1 - level` for the standard normal distribution.
pub(crate) fn normal_quantile<T: Float>(level: T) -> T {
    solve_decreasing(|z| normal_sf(z) * T::TWO, T::ONE - level)
}

fn check_level<T: Float>(level: T) -> Result<(), Error> {
    if level.is_finite() && level > T::ZERO && level < T::ONE {
        Ok(())
    } else {
        Err(invalid("level", "must be finite, above 0 and below 1"))
    }
}

fn check_pair<T: Float>(x: &[T], y: &[T], min_len: usize) -> Result<T, Error> {
    let n = check_data("x", x, min_len)?;
    check_data("y", y, min_len)?;
    if x.len() == y.len() {
        Ok(n)
    } else {
        Err(invalid("y", "must have the length of x"))
    }
}

fn check_weights<T: Float>(x: &[T], weights: &[T]) -> Result<(), Error> {
    check_data("weights", weights, x.len())?;
    if weights.len() != x.len() {
        return Err(invalid("weights", "must have the length of x"));
    }
    if weights.iter().any(|&w| w < T::ZERO) {
        return Err(invalid("weights", "must not be negative"));
    }
    Ok(())
}

/// Slope test: `(t, p)`; an exact fit gives an infinite `t` and `p = 0`.
fn slope_test<T: Float>(slope: T, se: T, df: T) -> Result<(T, T), Error> {
    if se > T::ZERO {
        let t = slope / se;
        Ok((value(t)?, student_two_sided_p(t, df)))
    } else if slope > T::ZERO {
        Ok((T::INFINITY, T::ZERO))
    } else if slope < T::ZERO {
        Ok((-T::INFINITY, T::ZERO))
    } else {
        Err(no_value("slope and its standard error are both zero"))
    }
}

// ---------------------------------------------------------------------------------------
// Simple, weighted, origin and band
// ---------------------------------------------------------------------------------------

struct Moments<T> {
    w: T,
    nz: T,
    xbar: T,
    ybar: T,
    sxx: T,
    sxy: T,
    syy: T,
}

/// The weights as an iterator: all ones when there are none.
fn wts<T: Float>(w: Option<&[T]>, n: usize) -> impl Iterator<Item = T> + '_ {
    (0..n).map(move |i| w.map_or(T::ONE, |s| at(s, i)))
}

fn weighted_mean_of<T: Float>(v: &[T], w: Option<&[T]>, total: T) -> T {
    let mut s = Sum::new();
    for (&a, b) in v.iter().zip(wts(w, v.len())) {
        s.add(a * b);
    }
    let m = s.value() / total;
    let mut c = Sum::new();
    for (&a, b) in v.iter().zip(wts(w, v.len())) {
        c.add(b * (a - m));
    }
    m + c.value() / total
}

fn moments<T: Float>(x: &[T], y: &[T], w: Option<&[T]>) -> Result<Moments<T>, Error> {
    let mut tw = Sum::new();
    let mut positive = 0_usize;
    for v in wts(w, x.len()) {
        tw.add(v);
        positive += usize::from(v > T::ZERO);
    }
    let total = tw.value();
    if !(total > T::ZERO && total.is_finite()) {
        return Err(invalid("weights", "must have a positive finite sum"));
    }
    let (xbar, ybar) = (weighted_mean_of(x, w, total), weighted_mean_of(y, w, total));
    let (mut sxx, mut sxy, mut syy) = (Sum::new(), Sum::new(), Sum::new());
    for ((&a, &b), c) in x.iter().zip(y).zip(wts(w, x.len())) {
        let (dx, dy) = (a - xbar, b - ybar);
        sxx.add(c * dx * dx);
        sxy.add(c * dx * dy);
        syy.add(c * dy * dy);
    }
    Ok(Moments {
        w: total,
        nz: count(positive)?,
        xbar,
        ybar,
        sxx: sxx.value(),
        sxy: sxy.value(),
        syy: syy.value(),
    })
}

struct Line<T> {
    fit: LineFit<T>,
    xbar: T,
    ybar: T,
    sxx: T,
    w: T,
}

fn line_core<T: Float>(x: &[T], y: &[T], w: Option<&[T]>) -> Result<Line<T>, Error> {
    let m = moments(x, y, w)?;
    if m.nz < T::from_f64(3.0) {
        return Err(invalid("x", "needs at least 3 points with positive weight"));
    }
    if !gt(m.sxx, T::ZERO) {
        return Err(invalid("x", "all x are equal"));
    }
    let slope = value(m.sxy / m.sxx)?;
    let mut ssr = Sum::new();
    for ((&a, &b), c) in x.iter().zip(y).zip(wts(w, x.len())) {
        let r = (b - m.ybar) - slope * (a - m.xbar);
        ssr.add(c * r * r);
    }
    let ssr = ssr.value();
    if !gt(m.syy, T::ZERO) {
        return Err(no_value("y is constant: r_squared is not defined"));
    }
    let df = m.nz - T::TWO;
    let sigma2 = ssr / df;
    let slope_var = sigma2 / m.sxx;
    let slope_se = slope_var.sqrt();
    let (t_slope, p_slope) = slope_test(slope, slope_se, df)?;
    let fit = LineFit {
        slope,
        intercept: value(m.ybar - slope * m.xbar)?,
        slope_se,
        intercept_se: value((sigma2 / m.w + slope_var * m.xbar * m.xbar).sqrt())?,
        covariance: value(-m.xbar * slope_var)?,
        r_squared: T::ONE - ssr / m.syy,
        residual_sd: sigma2.sqrt(),
        t_slope,
        p_slope,
        df,
    };
    Ok(Line {
        fit,
        xbar: m.xbar,
        ybar: m.ybar,
        sxx: m.sxx,
        w: m.w,
    })
}

/// Fits `y = intercept + slope x` by least squares. Use it for the plain straight line and its
/// uncertainty.
///
/// Returns the slope, intercept, their standard errors, their covariance, `r_squared`, the
/// residual standard deviation, the t statistic of the slope and its two-sided p-value
/// (Student t, `n - 2` degrees of freedom). The sums are centred, so x values far from 0
/// (years, for example) keep their digits. Units: see the module page. The p-value is exact to
/// about `eps` times `df ln df` in relative terms.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` or `"y"` for fewer than 3 points, a NaN or infinite value,
/// different lengths, or all `x` equal. [`Error::NoValue`] when `y` is constant or a result is
/// not finite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::linear_fit;
/// let fit = linear_fit(&[1.0_f64, 2.0, 3.0, 4.0], &[2.0, 4.1, 5.9, 8.0]).unwrap();
/// assert!((fit.slope - 1.98).abs() < 1e-12);
/// assert!(linear_fit(&[1.0_f64, 1.0, 1.0], &[1.0, 2.0, 3.0]).is_err());
/// ```
///
/// # See also
/// [`linear_fit_weighted()`]; reading: [Simple linear regression](https://en.wikipedia.org/wiki/Simple_linear_regression).
///
/// # References
///
/// Method: `docs/methods/regression.md#linear_fit`.
pub fn linear_fit<T: Float>(x: &[T], y: &[T]) -> Result<LineFit<T>, Error> {
    check_pair(x, y, 3)?;
    line_core(x, y, None).map(|l| l.fit)
}

/// Fits the weighted least-squares line. Use it when the observations differ in reliability.
///
/// Minimises `sum w (y - intercept - slope x)^2`. The weights are reliability weights (the
/// variance of `y_i` is proportional to `1 / w_i`): the residual variance is
/// `sum w r^2 / (m - 2)` with `m` the number of positive weights. Weights that are all equal
/// give the result of [`linear_fit()`]. Weights have no unit; a scale factor on all weights
/// changes no result. Needs 3 positive weights.
///
/// # Errors
///
/// As [`linear_fit()`], and [`Error::InvalidInput`] `"weights"` for a different length, a
/// negative or non-finite weight, or a sum that is not positive.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::linear_fit_weighted;
/// let x = [1.0_f64, 2.0, 3.0, 4.0];
/// let fit = linear_fit_weighted(&x, &[2.0, 4.1, 5.9, 8.0], &[1.0; 4]).unwrap();
/// assert!((fit.slope - 1.98).abs() < 1e-12);
/// assert!(linear_fit_weighted(&x, &[2.0, 4.1, 5.9, 8.0], &[1.0; 3]).is_err());
/// ```
///
/// # See also
/// [`linear_fit()`]; reading: [Weighted least squares](https://en.wikipedia.org/wiki/Weighted_least_squares).
///
/// # References
///
/// Method: `docs/methods/regression.md#linear_fit_weighted`.
pub fn linear_fit_weighted<T: Float>(x: &[T], y: &[T], weights: &[T]) -> Result<LineFit<T>, Error> {
    check_pair(x, y, 3)?;
    check_weights(x, weights)?;
    line_core(x, y, Some(weights)).map(|l| l.fit)
}

/// Fits `y = slope x` through the origin. Use it when the line must pass through (0, 0).
///
/// `slope = sum x y / sum x^2`; `df = n - 1`; `r_squared` is the uncentred
/// `1 - SSR / sum y^2` (it is not comparable with the centred value of [`linear_fit()`]).
/// Needs 2 points.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"` or `"y"` for fewer than 2 points, a non-finite value, different
/// lengths, or all `x` zero. [`Error::NoValue`] when every `y` is zero or a result is not finite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::linear_fit_origin;
/// let fit = linear_fit_origin(&[1.0_f64, 2.0, 3.0], &[2.0, 4.0, 6.0]).unwrap();
/// assert!((fit.slope - 2.0).abs() < 1e-14);
/// assert!(linear_fit_origin(&[0.0_f64, 0.0], &[1.0, 2.0]).is_err());
/// ```
///
/// # See also
/// [`linear_fit()`]; reading: [Regression through the origin](https://en.wikipedia.org/wiki/Regression_toward_the_mean).
///
/// # References
///
/// Method: `docs/methods/regression.md#linear_fit_origin`.
pub fn linear_fit_origin<T: Float>(x: &[T], y: &[T]) -> Result<OriginFit<T>, Error> {
    let n = check_pair(x, y, 2)?;
    let (mut sxx, mut sxy, mut syy) = (Sum::new(), Sum::new(), Sum::new());
    for (&a, &b) in x.iter().zip(y) {
        sxx.add(a * a);
        sxy.add(a * b);
        syy.add(b * b);
    }
    let (sxx, sxy, syy) = (sxx.value(), sxy.value(), syy.value());
    if !gt(sxx, T::ZERO) {
        return Err(invalid("x", "all x are zero"));
    }
    if !gt(syy, T::ZERO) {
        return Err(no_value("every y is zero: r_squared is not defined"));
    }
    let slope = value(sxy / sxx)?;
    let mut ssr = Sum::new();
    for (&a, &b) in x.iter().zip(y) {
        let r = b - slope * a;
        ssr.add(r * r);
    }
    let ssr = ssr.value();
    let df = n - T::ONE;
    let sigma2 = ssr / df;
    let slope_se = (sigma2 / sxx).sqrt();
    let (t_slope, p_slope) = slope_test(slope, slope_se, df)?;
    Ok(OriginFit {
        slope,
        slope_se,
        r_squared: T::ONE - ssr / syy,
        residual_sd: sigma2.sqrt(),
        t_slope,
        p_slope,
        df,
    })
}

/// Confidence and prediction band of the least-squares line at `at`. Use it to give the range
/// of the mean line or of one new observation at one `x`.
///
/// With `h = 1 / n + (at - mean x)^2 / Sxx`, the half widths are `t sd sqrt(h)` (confidence)
/// and `t sd sqrt(1 + h)` (prediction); `t` is the two-sided Student t quantile for `level` and
/// `n - 2` degrees of freedom. `level` is a probability, for example 0.95. Same unit as `y`.
///
/// # Errors
///
/// As [`linear_fit()`], and [`Error::InvalidInput`] `"at"` for a non-finite `at` and `"level"` for
/// a level outside the open interval (0, 1).
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::linear_band;
/// let b = linear_band(&[1.0_f64, 2.0, 3.0, 4.0], &[2.0, 4.1, 5.9, 8.0], 2.5, 0.95).unwrap();
/// assert!(b.conf_lower < b.estimate && b.estimate < b.conf_upper);
/// assert!(b.pred_lower < b.conf_lower && b.conf_upper < b.pred_upper);
/// ```
///
/// # See also
/// [`linear_fit()`]; reading: [Confidence and prediction bands](https://en.wikipedia.org/wiki/Confidence_and_prediction_bands).
///
/// # References
///
/// Method: `docs/methods/regression.md#linear_band`.
pub fn linear_band<T: Float>(x: &[T], y: &[T], at: T, level: T) -> Result<Band<T>, Error> {
    check_pair(x, y, 3)?;
    if !at.is_finite() {
        return Err(invalid("at", "must be finite"));
    }
    check_level(level)?;
    let l = line_core(x, y, None)?;
    let estimate = value(l.ybar + l.fit.slope * (at - l.xbar))?;
    let d = at - l.xbar;
    let h = T::ONE / l.w + d * d / l.sxx;
    let q = student_quantile(l.fit.df, level) * l.fit.residual_sd;
    let (conf, pred) = (q * h.sqrt(), q * (T::ONE + h).sqrt());
    Ok(Band {
        estimate,
        conf_lower: value(estimate - conf)?,
        conf_upper: value(estimate + conf)?,
        pred_lower: value(estimate - pred)?,
        pred_upper: value(estimate + pred)?,
    })
}

// ---------------------------------------------------------------------------------------
// QR: polynomial and multiple regression
// ---------------------------------------------------------------------------------------

/// Gives the work length for a QR fit. Use it to size the work slice of [`multi_fit()`] and
/// [`poly_fit()`].
///
/// For `n` points and `p` coefficients the length is `n p + n + 3 p` elements. It returns
/// `usize::MAX` when the size overflows.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::fit_work_len;
/// assert_eq!(fit_work_len(10, 3), 49);
/// ```
///
/// # See also
/// [`multi_fit()`]; reading: [QR decomposition](https://en.wikipedia.org/wiki/QR_decomposition).
///
/// # References
///
/// Method: `docs/methods/regression.md#fit_work_len`.
#[must_use]
pub fn fit_work_len(n: usize, p: usize) -> usize {
    n.checked_mul(p)
        .and_then(|v| v.checked_add(n))
        .and_then(|v| v.checked_add(p.checked_mul(3)?))
        .unwrap_or(usize::MAX)
}

struct Parts<'a, T> {
    a: &'a mut [T],
    b: &'a mut [T],
    z: &'a mut [T],
    rd: &'a mut [T],
    cn: &'a mut [T],
}

fn split_work<T: Float>(work: &mut [T], n: usize, p: usize) -> Result<Parts<'_, T>, Error> {
    check_len("work", work.len(), fit_work_len(n, p))?;
    let short = || invalid("work", "is too short");
    let (a, rest) = work.split_at_mut_checked(n * p).ok_or_else(short)?;
    let (b, rest) = rest.split_at_mut_checked(n).ok_or_else(short)?;
    let (z, rest) = rest.split_at_mut_checked(p).ok_or_else(short)?;
    let (rd, rest) = rest.split_at_mut_checked(p).ok_or_else(short)?;
    let cn = rest.get_mut(..p).ok_or_else(short)?;
    Ok(Parts { a, b, z, rd, cn })
}

/// The 2-norm of `v`, scaled by the largest magnitude so that nothing overflows.
fn norm2<T: Float>(v: impl Iterator<Item = T> + Clone) -> T {
    let m = v.clone().fold(T::ZERO, |acc, e| acc.max(e.abs()));
    if !gt(m, T::ZERO) {
        return T::ZERO;
    }
    let mut s = Sum::new();
    for e in v {
        let r = e / m;
        s.add(r * r);
    }
    m * s.value().sqrt()
}

/// Applies `I - 2 v v' / v'v` to `col` below row `k`; `v` is `vk` followed by `tail`.
fn reflect<T: Float>(tail: &[T], k: usize, vk: T, vtv: T, col: &mut [T]) {
    let mut d = Sum::new();
    d.add(vk * at(col, k));
    for (i, &vi) in tail.iter().enumerate() {
        d.add(vi * at(col, k + 1 + i));
    }
    let f = T::TWO * d.value() / vtv;
    put(col, k, at(col, k) - f * vk);
    for (i, &vi) in tail.iter().enumerate() {
        put(col, k + 1 + i, at(col, k + 1 + i) - f * vi);
    }
}

/// Householder triangularisation of the column-major `a` (`n` by `p`); `b` becomes `Q' b`.
fn factor<T: Float>(parts: &mut Parts<'_, T>, n: usize, p: usize) -> Result<(), Error> {
    for (j, col) in parts.a.chunks_exact(n).enumerate() {
        put(parts.cn, j, norm2(col.iter().copied()));
    }
    let tol = count::<T>(n + p)? * T::EPSILON;
    for k in 0..p {
        let (head, later) = parts.a.split_at_mut((k + 1) * n);
        let colk = head.get(k * n + k..).unwrap_or_default();
        let akk = at(colk, 0);
        let norm = norm2(colk.iter().copied());
        if !gt(norm, tol * at(parts.cn, k)) {
            return Err(no_value("the design matrix is rank deficient"));
        }
        let s = if akk < T::ZERO { -T::ONE } else { T::ONE };
        let vk = akk + s * norm;
        let vtv = T::TWO * norm * (norm + akk.abs());
        put(parts.rd, k, -s * norm);
        let tail = colk.get(1..).unwrap_or_default();
        for col in later.chunks_exact_mut(n) {
            reflect(tail, k, vk, vtv, col);
        }
        reflect(tail, k, vk, vtv, parts.b);
    }
    Ok(())
}

/// Solves `R c = b` and the standard errors from the rows of `R^-1`.
fn back_substitute<T: Float>(
    parts: &mut Parts<'_, T>,
    n: usize,
    p: usize,
    coef: &mut [T],
    se: &mut [T],
) {
    let r = |j: usize, l: usize| at(parts.a, l * n + j);
    for j in (0..p).rev() {
        let mut s = Sum::new();
        for l in j + 1..p {
            s.add(r(j, l) * at(coef, l));
        }
        put(coef, j, (at(parts.b, j) - s.value()) / at(parts.rd, j));
    }
    for e in se.iter_mut().take(p) {
        *e = T::ZERO;
    }
    for c in 0..p {
        put(parts.z, c, T::ONE / at(parts.rd, c));
        for j in (0..c).rev() {
            let mut s = Sum::new();
            for l in j + 1..=c {
                s.add(r(j, l) * at(parts.z, l));
            }
            put(parts.z, j, -s.value() / at(parts.rd, j));
        }
        for j in 0..=c {
            let zj = at(parts.z, j);
            put(se, j, at(se, j) + zj * zj);
        }
    }
}

/// QR solve of the system already placed in `parts` (`a` column-major, `b` = y).
fn qr_solve<T: Float>(
    parts: &mut Parts<'_, T>,
    n: usize,
    p: usize,
    coef: &mut [T],
    se: &mut [T],
) -> Result<FitSummary<T>, Error> {
    check_len("coef", coef.len(), p)?;
    check_len("se", se.len(), p)?;
    let nf = count::<T>(n)?;
    let mut ys = Sum::new();
    for &v in parts.b.iter() {
        ys.add(v);
    }
    let ybar = ys.value() / nf;
    let mut sst = Sum::new();
    for &v in parts.b.iter() {
        sst.add((v - ybar) * (v - ybar));
    }
    let sst = sst.value();
    factor(parts, n, p)?;
    back_substitute(parts, n, p, coef, se);
    let mut ssr = Sum::new();
    for &v in parts.b.iter().skip(p) {
        ssr.add(v * v);
    }
    let ssr = ssr.value();
    let df = count::<T>(n - p)?;
    let sd = (ssr / df).sqrt();
    for e in se.iter_mut().take(p) {
        *e = sd * e.sqrt();
    }
    if !gt(sst, T::ZERO) {
        return Err(no_value("y is constant: r_squared is not defined"));
    }
    for &v in coef.iter().take(p).chain(se.iter().take(p)) {
        value(v)?;
    }
    Ok(FitSummary {
        r_squared: T::ONE - ssr / sst,
        residual_sd: sd,
        df,
    })
}

/// Fits `y = c0 + c1 (x - center) + ... + cd (x - center)^d` by Householder QR. Use it for a
/// polynomial trend; choose `center` near the middle of `x` (the mean) when `x` is far from 0.
///
/// `coef` and `se` (length at least `degree + 1`) receive the coefficients in ascending
/// powers and their standard errors. `work` holds at least [`fit_work_len()`]`(n, degree + 1)`
/// values. Needs `n > degree + 1`. The normal equations are never formed; a design that is
/// numerically rank deficient gives [`Error::NoValue`]. Relative error of the coefficients is
/// about `eps` times the condition number of the design matrix.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"`, `"y"` (too few points, non-finite, lengths), `"center"`
/// (non-finite), `"work"`, `"coef"` or `"se"` (too short). [`Error::NoValue`] for a rank
/// deficient design, a constant `y` or a result that is not finite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::{fit_work_len, poly_fit};
/// let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
/// let y = [1.0, 2.0, 5.0, 10.0, 17.0]; // 1 + t^2
/// let (mut work, mut c, mut se) = ([0.0; 32], [0.0; 3], [0.0; 3]);
/// assert!(fit_work_len(5, 3) <= 32);
/// poly_fit(&x, &y, 2, 0.0, &mut work, &mut c, &mut se).unwrap();
/// assert!((c[0] - 1.0).abs() < 1e-12 && c[1].abs() < 1e-12 && (c[2] - 1.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`multi_fit()`]; reading: [Polynomial regression](https://en.wikipedia.org/wiki/Polynomial_regression).
///
/// # References
///
/// Method: `docs/methods/regression.md#poly_fit`.
pub fn poly_fit<T: Float>(
    x: &[T],
    y: &[T],
    degree: usize,
    center: T,
    work: &mut [T],
    coef: &mut [T],
    se: &mut [T],
) -> Result<FitSummary<T>, Error> {
    let p = degree
        .checked_add(1)
        .ok_or_else(|| invalid("degree", "is too large"))?;
    let n = x.len();
    check_pair(
        x,
        y,
        p.checked_add(1)
            .ok_or_else(|| invalid("degree", "is too large"))?,
    )?;
    if !center.is_finite() {
        return Err(invalid("center", "must be finite"));
    }
    let mut parts = split_work(work, n, p)?;
    for (j, col) in parts.a.chunks_exact_mut(n).enumerate() {
        for (i, e) in col.iter_mut().enumerate() {
            *e = if j == 0 { T::ONE } else { at(x, i) - center };
        }
    }
    for j in 2..p {
        let (prev, cur) = parts.a.split_at_mut(j * n);
        let last = prev.get((j - 1) * n..).unwrap_or_default();
        for (e, &l) in cur.iter_mut().zip(last).take(n) {
            *e = *e * l;
        }
    }
    parts.b.copy_from_slice(y);
    qr_solve(&mut parts, n, p, coef, se)
}

/// Fits `y = X c` by Householder QR. Use it for several predictors; add a column of ones for a
/// constant term.
///
/// `design` is the `n` by `columns` matrix `X`, row-major (`design[i * columns + j]`), with
/// `n = y.len()`. `coef` and `se` (length at least `columns`) receive the coefficients and their
/// standard errors; `work` holds at least [`fit_work_len()`]`(n, columns)` values. Needs
/// `n > columns`. The normal equations are never formed.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"design"` (length not `n * columns`, non-finite, or `columns` 0),
/// `"y"`, `"work"`, `"coef"` or `"se"`. [`Error::NoValue`] for a rank deficient design or a
/// constant `y`.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::multi_fit;
/// let design = [1.0_f64, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0]; // [1, t]
/// let y = [1.0, 3.0, 5.0, 7.1];
/// let (mut work, mut c, mut se) = ([0.0; 32], [0.0; 2], [0.0; 2]);
/// multi_fit(&design, 2, &y, &mut work, &mut c, &mut se).unwrap();
/// assert!((c[1] - 2.03).abs() < 1e-12);
/// ```
///
/// # See also
/// [`poly_fit()`]; reading: [Linear regression](https://en.wikipedia.org/wiki/Linear_regression).
///
/// # References
///
/// Method: `docs/methods/regression.md#multi_fit`.
pub fn multi_fit<T: Float>(
    design: &[T],
    columns: usize,
    y: &[T],
    work: &mut [T],
    coef: &mut [T],
    se: &mut [T],
) -> Result<FitSummary<T>, Error> {
    let (n, p) = (y.len(), columns);
    check_data(
        "y",
        y,
        p.checked_add(1)
            .ok_or_else(|| invalid("columns", "is too large"))?,
    )?;
    if p == 0 || design.len() != n.saturating_mul(p) {
        return Err(invalid("design", "must hold n * columns values"));
    }
    check_data("design", design, 0)?;
    let mut parts = split_work(work, n, p)?;
    for (j, col) in parts.a.chunks_exact_mut(n).enumerate() {
        for (i, e) in col.iter_mut().enumerate() {
            *e = at(design, i * p + j);
        }
    }
    parts.b.copy_from_slice(y);
    qr_solve(&mut parts, n, p, coef, se)
}

// ---------------------------------------------------------------------------------------
// Theil-Sen
// ---------------------------------------------------------------------------------------

/// Gives the work length for the Theil-Sen line. Use it to size the work slice of [`theil_sen()`].
///
/// For `n` points the length is the larger of `n (n - 1) / 2` and `n`. It returns `usize::MAX`
/// when the size overflows.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::theil_sen_work_len;
/// assert_eq!(theil_sen_work_len(5), 10);
/// ```
///
/// # See also
/// [`theil_sen()`]; reading: [Theil-Sen estimator](https://en.wikipedia.org/wiki/Theil%E2%80%93Sen_estimator).
///
/// # References
///
/// Method: `docs/methods/regression.md#theil_sen_work_len`.
#[must_use]
pub fn theil_sen_work_len(n: usize) -> usize {
    n.checked_mul(n.saturating_sub(1))
        .map_or(usize::MAX, |v| (v / 2).max(n))
}

/// The largest index in `[0, max]` whose count is at most `v` (0 when `v` is below 0).
fn floor_index<T: Float>(v: T, max: usize) -> usize {
    let (mut low, mut high) = (0, max);
    while low < high {
        let mid = high - (high - low) / 2;
        if count_of::<T>(mid).is_some_and(|c| c <= v) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

/// The Theil-Sen line: the median of the slopes of all pairs of points. Use it for a line that
/// resists outliers, with a range for the slope.
///
/// Slopes `(y_j - y_i) / (x_j - x_i)` are taken over the `N` pairs with different `x`; the
/// slope is their median and the intercept is the median of `y - slope x`. The range of the
/// slope is the sorted slopes at the 0-based positions `lo = floor((N - C) / 2)` and
/// `N - 1 - lo`, with `C = z sqrt(n (n - 1) (2 n + 5) / 18)` (the standard deviation of
/// Kendall's S for no ties) and `z` the two-sided normal quantile of `level`; `lo` is not below
/// 0. This is a normal approximation. `work` holds at least [`theil_sen_work_len()`]`(n)` values.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"x"`, `"y"` (fewer than 2 points, non-finite, lengths, all `x`
/// equal), `"level"` (not in (0, 1)) or `"work"` (too short). [`Error::NoValue`] when a slope is
/// not finite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::regression::theil_sen;
/// let mut work = [0.0_f64; 16];
/// let x = [1.0, 2.0, 3.0, 4.0, 5.0];
/// let y = [2.0, 4.0, 6.0, 8.0, 100.0];
/// let t = theil_sen(&x, &y, 0.9, &mut work).unwrap();
/// assert!((t.slope - 2.0).abs() < 1e-12);
/// ```
///
/// # See also
/// [`linear_fit()`]; reading: [Theil-Sen estimator](https://en.wikipedia.org/wiki/Theil%E2%80%93Sen_estimator).
///
/// # References
///
/// Method: `docs/methods/regression.md#theil_sen`.
pub fn theil_sen<T: Float>(
    x: &[T],
    y: &[T],
    level: T,
    work: &mut [T],
) -> Result<TheilSen<T>, Error> {
    let nf = check_pair(x, y, 2)?;
    check_level(level)?;
    let n = x.len();
    check_len("work", work.len(), theil_sen_work_len(n))?;
    let mut pairs = 0;
    for i in 0..n {
        for j in i + 1..n {
            let dx = at(x, j) - at(x, i);
            if dx != T::ZERO {
                put(work, pairs, value((at(y, j) - at(y, i)) / dx)?);
                pairs += 1;
            }
        }
    }
    if pairs == 0 {
        return Err(invalid("x", "all x are equal"));
    }
    let slopes = work.get_mut(..pairs).unwrap_or_default();
    slopes.sort_unstable_by(Float::total_cmp);
    let mid = pairs / 2;
    let slope = if pairs % 2 == 1 {
        at(slopes, mid)
    } else {
        midpoint(at(slopes, mid - 1), at(slopes, mid))
    };
    let c = normal_quantile(level)
        * (nf * (nf - T::ONE) * (T::TWO * nf + T::from_f64(5.0)) / T::from_f64(18.0)).sqrt();
    let lo = floor_index((count::<T>(pairs)? - c) * T::HALF, pairs - 1);
    let (slope_lower, slope_upper) = (at(slopes, lo), at(slopes, pairs - 1 - lo));
    let resid = work.get_mut(..n).unwrap_or_default();
    for (i, e) in resid.iter_mut().enumerate() {
        *e = at(y, i) - slope * at(x, i);
    }
    let intercept = median(resid)?;
    Ok(TheilSen {
        slope,
        intercept,
        slope_lower,
        slope_upper,
    })
}

#[rustfmt::skip]
#[path = "generated/regression.rs"]
mod forms;
pub use forms::*;
