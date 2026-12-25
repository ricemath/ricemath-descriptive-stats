//! Honest limits for the ratio of two sample means (Fieller's method).
//!
//! Functions: `ratio_of_means`, `ratio_of_means_from_summary`, `ratio_of_means_paired`.
//! The derivation is in `docs/expansion/ratio-of-means-rs.md` and the equations are in
//! `spec/ratio.yaml`.
//!
//! The set of ratios `r` for which the t test of `mean(x) - r mean(y) = 0` is not refused is
//! the answer. It is a bounded interval only when the mean of `y` is clearly not zero. The
//! result says which of the five shapes it is, so a user cannot read a wrong pair of limits.
//! Nothing is allocated; the functions are generic over `f32` and `f64`.

use crate::error::{Error, check_data, invalid, no_value};
use crate::float::Float;
use crate::regression::student_quantile;
use crate::support::Sum;
use crate::t_tests::{Variances, check_confidence, check_count, check_finite, check_sd};

/// The shape of the set of ratios that the t test does not refuse.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum RatioKind<T> {
    /// The mean below the line is clearly not zero: every `r` with `lower <= r <= upper`.
    Bounded {
        /// The lower limit.
        lower: T,
        /// The upper limit.
        upper: T,
    },
    /// The mean below the line may be zero and the data are informative: every `r` with
    /// `r <= up_to` and every `r` with `r >= from` (`up_to <= from`).
    Outside {
        /// The first half-line is `(-infinity, up_to]`.
        up_to: T,
        /// The second half-line is `[from, infinity)`.
        from: T,
    },
    /// Every `r` with `r <= value`.
    AtMost(T),
    /// Every `r` with `r >= value`.
    AtLeast(T),
    /// Every ratio is accepted: the data say nothing about the ratio.
    Unlimited,
}

impl<T: Float> RatioKind<T> {
    /// Whether the ratio `r` is in the set. Use it to check a ratio against the limits without reading the shape yourself.
    ///
    /// # See also
    ///
    /// [`ratio_of_means`]; reading: [Fieller's theorem](https://en.wikipedia.org/wiki/Fieller%27s_theorem).
    #[must_use]
    pub fn contains(&self, r: T) -> bool {
        match *self {
            Self::Bounded { lower, upper } => r >= lower && r <= upper,
            Self::Outside { up_to, from } => r <= up_to || r >= from,
            Self::AtMost(v) => r <= v,
            Self::AtLeast(v) => r >= v,
            Self::Unlimited => true,
        }
    }
}

/// The result of a ratio of means: the estimate, the t quantile that was used and the limits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RatioResult<T> {
    /// `mean(x) / mean(y)`, with no unit.
    pub ratio: T,
    /// The degrees of freedom (not a whole number for the Welch form).
    pub df: T,
    /// The Student quantile at the stated confidence with `df`.
    pub t_quantile: T,
    /// The set of ratios that the t test does not refuse.
    pub kind: RatioKind<T>,
}

/// Standard errors of the two means (already divided by the root of the count), the
/// correlation of the two means, and the degrees of freedom.
struct Parts<T> {
    mx: T,
    my: T,
    sx: T,
    sy: T,
    rho: T,
    df: T,
}

/// The roots of the quadratic `a r^2 - 2 b r + c`, as `(small, large)`, without cancellation.
fn roots<T: Float>(a: T, b: T, c: T, root_d: T) -> (T, T) {
    let q = if b < T::ZERO { b - root_d } else { b + root_d };
    if q == T::ZERO {
        return (T::ZERO, T::ZERO);
    }
    let r1 = q / a;
    let r2 = c / q;
    if r1 <= r2 { (r1, r2) } else { (r2, r1) }
}

fn fieller<T: Float>(p: &Parts<T>, confidence: T) -> Result<RatioResult<T>, Error> {
    if p.my == T::ZERO {
        return Err(no_value(
            "the mean of y is zero, so the ratio is not defined",
        ));
    }
    let ratio = p.mx / p.my;
    if !ratio.is_finite() {
        return Err(no_value("the ratio is not finite"));
    }
    let t = student_quantile(p.df, confidence);
    if !t.is_finite() {
        return Err(no_value("the t quantile is not finite"));
    }
    let shape = |kind| RatioResult {
        ratio,
        df: p.df,
        t_quantile: t,
        kind,
    };
    if p.sx == T::ZERO && p.sy == T::ZERO {
        return Ok(shape(RatioKind::Bounded {
            lower: ratio,
            upper: ratio,
        }));
    }
    // A common scale keeps the squares in range; the ratio does not depend on it.
    let s = p.mx.abs().max(p.my.abs()).max(p.sx).max(p.sy);
    let (mx, my, sx, sy) = (p.mx / s, p.my / s, p.sx / s, p.sy / s);
    let c = p.rho * sx * sy;
    let t2 = t * t;
    let a = (my - t * sy) * (my + t * sy);
    let b = mx * my - t2 * c;
    let cc = (mx - t * sx) * (mx + t * sx);
    // The discriminant `b^2 - a cc` equals `t^2 (q - t^2 det)`: the large terms cancel by algebra.
    let q = sx * sx * my * my - T::TWO * c * mx * my + sy * sy * mx * mx;
    let det = (T::ONE - p.rho) * (T::ONE + p.rho) * sx * sx * sy * sy;
    let dh = q - t2 * det;
    let kind = if a > T::ZERO {
        let root_d = t * dh.max(T::ZERO).sqrt();
        let (lower, upper) = roots(a, b, cc, root_d);
        RatioKind::Bounded { lower, upper }
    } else if a < T::ZERO {
        if dh <= T::ZERO {
            RatioKind::Unlimited
        } else {
            let (up_to, from) = roots(a, b, cc, t * dh.sqrt());
            RatioKind::Outside { up_to, from }
        }
    } else if b > T::ZERO {
        RatioKind::AtLeast(cc / (T::TWO * b))
    } else if b < T::ZERO {
        RatioKind::AtMost(cc / (T::TWO * b))
    } else if cc <= T::ZERO {
        RatioKind::Unlimited
    } else {
        return Err(no_value("no ratio is accepted"));
    };
    Ok(shape(kind))
}

/// Welch degrees of freedom of `mean(x) - r mean(y)` at the estimated ratio, from the standard errors.
fn welch_df<T: Float>(sx: T, sy_scaled: T, n1: T, n2: T) -> T {
    // `sy_scaled` is `|ratio| * se(y)`; both are scaled by their larger one so no square overflows.
    let m = sx.max(sy_scaled);
    if m == T::ZERO {
        return n1 + n2 - T::TWO;
    }
    let (u, w) = (sx / m, sy_scaled / m);
    let (a, b) = (u * u, w * w);
    let tot = a + b;
    let (wa, wb) = (a / tot, b / tot);
    T::ONE / (wa * wa / (n1 - T::ONE) + wb * wb / (n2 - T::ONE))
}

fn summary_core<T: Float>(
    (mean1, sd1, n1): (T, T, T),
    (mean2, sd2, n2): (T, T, T),
    variances: Variances,
    confidence: T,
) -> Result<RatioResult<T>, Error> {
    let (sx, sy, df) = match variances {
        Variances::Pooled => {
            let df = n1 + n2 - T::TWO;
            let m = sd1.max(sd2);
            let sp = if m == T::ZERO {
                T::ZERO
            } else {
                let (u, w) = (sd1 / m, sd2 / m);
                m * (((n1 - T::ONE) * u * u + (n2 - T::ONE) * w * w) / df).sqrt()
            };
            (sp / n1.sqrt(), sp / n2.sqrt(), df)
        }
        Variances::Welch => {
            let (sx, sy) = (sd1 / n1.sqrt(), sd2 / n2.sqrt());
            if mean2 == T::ZERO {
                (sx, sy, n1 + n2 - T::TWO)
            } else {
                let df = welch_df(sx, (mean1 / mean2).abs() * sy, n1, n2);
                (sx, sy, df)
            }
        }
    };
    fieller(
        &Parts {
            mx: mean1,
            my: mean2,
            sx,
            sy,
            rho: T::ZERO,
            df,
        },
        confidence,
    )
}

/// Mean and standard deviation (divisor `n - 1`) of a sample, two passes, compensated.
fn mean_sd<T: Float>(v: &[T], n: T) -> (T, T) {
    let mut s = Sum::new();
    for &a in v {
        s.add(a);
    }
    let m = s.value() / n;
    let (mut q, mut c) = (Sum::new(), Sum::new());
    for &a in v {
        q.add((a - m) * (a - m));
        c.add(a - m);
    }
    let corr = c.value();
    (
        m,
        ((q.value() - corr * corr / n) / (n - T::ONE))
            .max(T::ZERO)
            .sqrt(),
    )
}

/// Ratio of the means of `x` and `y` with Fieller's limits. Use it to compare a treated and a control group by the ratio of the means when the mean of `y` may be near zero.
///
/// The limits are the ratios `r` for which the t test of `mean(x) - r mean(y) = 0` is not
/// refused at `confidence`. With [`Variances::Pooled`] the variance is pooled and
/// `df = n1 + n2 - 2` (exact for normal data). With [`Variances::Welch`] the degrees of freedom
/// are the Welch value at the estimated ratio; this is an approximation. The shape of the
/// result is in [`RatioKind`]: the limits are an ordinary interval only when the mean of `y`
/// is clearly not zero. When both samples are constant the limits equal the ratio.
///
/// # Errors
///
/// `InvalidInput` for `x` or `y` (fewer than 2 values, not finite) and `confidence`;
/// `NoValue` when the mean of `y` is zero.
///
/// # See also
///
/// [`ratio_of_means_from_summary`], [`ratio_of_means_paired`], [`crate::t_test_two_sample`]; reading: [Fieller's theorem](https://en.wikipedia.org/wiki/Fieller%27s_theorem).
///
/// # References
///
/// Fieller, E. C. (1954). Some Problems in Interval Estimation. Journal of the Royal
/// Statistical Society Series B 16(2), 175-185. doi:10.1111/j.2517-6161.1954.tb00159.x
/// (cited for the method of the interval; not read, no locator).
/// Welch, B. L. (1947). The generalization of 'Student's' problem when several different
/// population variances are involved. Biometrika 34(1-2), 28-35. doi:10.1093/biomet/34.1-2.28
/// (cited for the degrees of freedom of the unequal-variance form; not read, no locator).
/// The quadratic and the form of its discriminant are derived in
/// `docs/expansion/ratio-of-means-rs.md`.
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::{ratio_of_means, RatioKind, Variances};
/// let treated = [12.0_f64, 13.5, 11.8, 12.9, 13.1];
/// let control = [6.1_f64, 5.8, 6.4, 6.0, 5.7];
/// let r = ratio_of_means(&treated, &control, Variances::Pooled, 0.95)?;
/// assert!(matches!(r.kind, RatioKind::Bounded { .. }));
/// assert!(r.kind.contains(r.ratio));
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
pub fn ratio_of_means<T: Float>(
    x: &[T],
    y: &[T],
    variances: Variances,
    confidence: T,
) -> Result<RatioResult<T>, Error> {
    let n1 = check_data("x", x, 2)?;
    let n2 = check_data("y", y, 2)?;
    check_confidence(confidence)?;
    let (m1, s1) = mean_sd(x, n1);
    let (m2, s2) = mean_sd(y, n2);
    summary_core((m1, s1, n1), (m2, s2, n2), variances, confidence)
}

/// Ratio of the means from the mean, standard deviation (divisor `n - 1`) and count of each group. Use it when a paper gives only the summary numbers of a treated and a control group.
///
/// The method and the result are those of [`ratio_of_means`].
///
/// # Errors
///
/// `InvalidInput` for a mean, a standard deviation (not finite or negative), a count below 2
/// and `confidence`; `NoValue` when `mean2` is 0.
///
/// # See also
///
/// [`ratio_of_means`], [`ratio_of_means_paired`]; reading: [Fieller's theorem](https://en.wikipedia.org/wiki/Fieller%27s_theorem).
///
/// # References
///
/// As [`ratio_of_means`]: Fieller (1954), doi:10.1111/j.2517-6161.1954.tb00159.x, and
/// Welch (1947), doi:10.1093/biomet/34.1-2.28; neither was read, no locator.
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::{ratio_of_means_from_summary, RatioKind, Variances};
/// let r = ratio_of_means_from_summary(12.5_f64, 0.7, 5, 6.0, 0.3, 5, Variances::Welch, 0.95)?;
/// assert!(matches!(r.kind, RatioKind::Bounded { .. }));
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
pub fn ratio_of_means_from_summary<T: Float>(
    mean1: T,
    sd1: T,
    n1: usize,
    mean2: T,
    sd2: T,
    n2: usize,
    variances: Variances,
    confidence: T,
) -> Result<RatioResult<T>, Error> {
    check_finite("mean1", mean1)?;
    check_sd("sd1", sd1)?;
    let a = check_count("n1", n1)?;
    check_finite("mean2", mean2)?;
    check_sd("sd2", sd2)?;
    let b = check_count("n2", n2)?;
    check_confidence(confidence)?;
    summary_core((mean1, sd1, a), (mean2, sd2, b), variances, confidence)
}

/// Ratio of the means of paired samples with Fieller's limits. Use it when each value of `x` belongs to the same item as the value of `y`, for example before and after.
///
/// The variance of each mean and their covariance come from the pairs (divisor `n - 1`) and
/// `df = n - 1` (exact for normal data). The shape of the result is in [`RatioKind`].
///
/// # Errors
///
/// `InvalidInput` for `x` or `y` (fewer than 2 values, not finite, or different lengths) and
/// `confidence`; `NoValue` when the mean of `y` is zero.
///
/// # See also
///
/// [`ratio_of_means`], [`crate::t_test_paired`]; reading: [Fieller's theorem](https://en.wikipedia.org/wiki/Fieller%27s_theorem).
///
/// # References
///
/// Fieller (1954), doi:10.1111/j.2517-6161.1954.tb00159.x, for the method (not read, no
/// locator); the covariance form is derived in `docs/expansion/ratio-of-means-rs.md`.
///
/// # Examples
/// ```
/// use ricemath_descriptive_stats::{ratio_of_means_paired, RatioKind};
/// let before = [10.0_f64, 12.0, 9.5, 11.0, 10.5, 12.5];
/// let after = [5.2_f64, 6.1, 4.6, 5.8, 5.1, 6.4];
/// let r = ratio_of_means_paired(&before, &after, 0.95)?;
/// assert!(matches!(r.kind, RatioKind::Bounded { .. }));
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
pub fn ratio_of_means_paired<T: Float>(
    x: &[T],
    y: &[T],
    confidence: T,
) -> Result<RatioResult<T>, Error> {
    let n = check_data("x", x, 2)?;
    check_data("y", y, 2)?;
    if x.len() != y.len() {
        return Err(invalid("y", "must have the length of x"));
    }
    check_confidence(confidence)?;
    let (mx, sdx) = mean_sd(x, n);
    let (my, sdy) = mean_sd(y, n);
    let mut cov = Sum::new();
    for (&a, &b) in x.iter().zip(y.iter()) {
        cov.add((a - mx) * (b - my));
    }
    let rho = if sdx > T::ZERO && sdy > T::ZERO {
        let r = cov.value() / (n - T::ONE) / sdx / sdy;
        r.max(-T::ONE).min(T::ONE)
    } else {
        T::ZERO
    };
    fieller(
        &Parts {
            mx,
            my,
            sx: sdx / n.sqrt(),
            sy: sdy / n.sqrt(),
            rho,
            df: n - T::ONE,
        },
        confidence,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_case_gives_half_lines() {
        // t = 1 is not a real quantile, so the core is called through `Parts` with df chosen
        // and the quantile is checked after: a = 0 needs |my| = t sy, so build it from t.
        let t = student_quantile(5.0_f64, 0.9);
        let p = |mx: f64| Parts {
            mx,
            my: t,
            sx: 1.0,
            sy: 1.0,
            rho: 0.0,
            df: 5.0,
        };
        let up = fieller(&p(4.0), 0.9).unwrap();
        let down = fieller(&p(-4.0), 0.9).unwrap();
        // The scale is 4, a power of two, so `a` is exactly zero.
        assert!(matches!(up.kind, RatioKind::AtLeast(_)));
        assert!(matches!(down.kind, RatioKind::AtMost(_)));
    }

    #[test]
    fn contains_follows_the_shape() {
        let k = RatioKind::Outside {
            up_to: -1.0_f64,
            from: 2.0,
        };
        assert!(k.contains(-3.0) && k.contains(2.0) && !k.contains(0.0));
        assert!(RatioKind::<f64>::Unlimited.contains(0.0));
        assert!(
            RatioKind::AtMost(1.0_f64).contains(1.0) && !RatioKind::AtMost(1.0_f64).contains(2.0)
        );
        assert!(
            RatioKind::AtLeast(1.0_f64).contains(2.0) && !RatioKind::AtLeast(1.0_f64).contains(0.0)
        );
    }
}
