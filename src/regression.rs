//! Linear regression: simple, weighted and through the origin; confidence and prediction bands;
//! polynomial and multiple regression by Householder QR; the Theil-Sen line.
//!
//! Row: `STATS-LINEAR-REGRESSION-RS`. The equations are derived from the definition of least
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

use crate::error::{check_data, check_len, invalid, no_value, value};
use crate::float::Float;
use crate::order::median;
use crate::support::{count_of, midpoint, normal_sf, Sum};
use crate::Error;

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
fn inc_beta<T: Float>(a: T, b: T, x: T, xc: T) -> T {
    if x <= T::ZERO {
        return T::ZERO;
    }
    if xc <= T::ZERO {
        return T::ONE;
    }
    let front = (((a + b).ln_gamma() - a.ln_gamma() - b.ln_gamma()) + a * x.ln() + b * xc.ln())
        .exp();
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
fn student_quantile<T: Float>(df: T, level: T) -> T {
    solve_decreasing(|t| student_two_sided_p(t, df), T::ONE - level)
}

/// The `z` with `P(|Z| >= z) = 1 - level` for the standard normal distribution.
fn normal_quantile<T: Float>(level: T) -> T {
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

fn weighted_mean_of<T: Float>(v: &[T], w: &[T], total: T) -> T {
    let mut s = Sum::new();
    for (&a, &b) in v.iter().zip(w) {
        s.add(a * b);
    }
    let m = s.value() / total;
    let mut c = Sum::new();
    for (&a, &b) in v.iter().zip(w) {
        c.add(b * (a - m));
    }
    m + c.value() / total
}

fn moments<T: Float>(x: &[T], y: &[T], w: &[T]) -> Result<Moments<T>, Error> {
    let mut tw = Sum::new();
    let mut positive = 0_usize;
    for &v in w {
        tw.add(v);
        positive += usize::from(v > T::ZERO);
    }
    let total = tw.value();
    if !(total > T::ZERO && total.is_finite()) {
        return Err(invalid("weights", "must have a positive finite sum"));
    }
    let (xbar, ybar) = (weighted_mean_of(x, w, total), weighted_mean_of(y, w, total));
    let (mut sxx, mut sxy, mut syy) = (Sum::new(), Sum::new(), Sum::new());
    for ((&a, &b), &c) in x.iter().zip(y).zip(w) {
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

fn line_core<T: Float>(x: &[T], y: &[T], w: &[T]) -> Result<Line<T>, Error> {
    let m = moments(x, y, w)?;
    if m.nz < T::from_f64(3.0) {
        return Err(invalid("x", "needs at least 3 points with positive weight"));
    }
    if !(m.sxx > T::ZERO) {
        return Err(invalid("x", "all x are equal"));
    }
    let slope = value(m.sxy / m.sxx)?;
    let mut ssr = Sum::new();
    for ((&a, &b), &c) in x.iter().zip(y).zip(w) {
        let r = (b - m.ybar) - slope * (a - m.xbar);
        ssr.add(c * r * r);
    }
    let ssr = ssr.value();
    if !(m.syy > T::ZERO) {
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
pub fn linear_fit<T: Float>(x: &[T], y: &[T]) -> Result<LineFit<T>, Error> {
    check_pair(x, y, 3)?;
    let ones = ones_like(x.len());
    line_core(x, y, &ones).map(|l| l.fit)
}

/// An all-ones weight view is built by iterating, so no allocation is needed.
fn ones_like<T: Float>(n: usize) -> Ones<T> {
    Ones { n, one: T::ONE }
}

/// The unit weights as a slice-like value for the unweighted fits.
struct Ones<T> {
    n: usize,
    one: T,
}

impl<'a, T> IntoIterator for &'a Ones<T> {
    type Item = &'a T;
    type IntoIter = core::iter::Take<core::iter::Repeat<&'a T>>;
    fn into_iter(self) -> Self::IntoIter {
        core::iter::repeat(&self.one).take(self.n)
    }
}
