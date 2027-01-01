//! Tests of three or more groups: one-way analysis of variance and the Kruskal-Wallis test.
//!
//! Sources (see `spec/anova.yaml`): NIST/SEMATECH e-Handbook of Statistical Methods, section
//! 7.4.3.3 (the ANOVA table) and section 7.4.1 (the rank test of several samples); both
//! `read: via`; the source was not read. The mean-centred forms below
//! are written from the equations of that text.
//!
//! The data rules of the crate hold: a NaN or an infinite value is an [`Error::InvalidInput`].
//! A sum of squares is a mean-centred two-pass sum (the data are shifted by one of their own
//! values first, so a large common offset keeps its digits), never a sum of squares minus the
//! square of a sum. The p-values are computed in `f64` inside the function and converted to `T`
//! at the end; a p-value has no unit. The sums of squares are in the unit of the data squared.
//!
//! There is no `_u` (uncertainty) form: the inputs are samples, not measurements with
//! uncertainties. The type `T` of `f32` or `f64` covers the `_f32` forms.

use crate::correlation::beta_lower;
use crate::error::{Error, check_data, check_len, invalid, no_value, value};
use crate::float::Float;
use crate::order::rank;
use crate::support::{Sum, count_of};
use crate::types::TieMethod;

/// The result of a one-way analysis of variance.
///
/// `eta_squared = SSB / SST`. `omega_squared = (SSB - (k - 1) MSW) / (SST + MSW)`. These are two
/// definitions in common use; they were not read from a source. `omega_squared` can be negative.
/// When the within variance is zero and the means differ, `f` is infinity and `p_value` is 0.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct AnovaResult<T> {
    /// The sum of squares between the groups, in the unit of the data squared.
    pub ss_between: T,
    /// The sum of squares within the groups, in the unit of the data squared.
    pub ss_within: T,
    /// The total sum of squares, `ss_between + ss_within`.
    pub ss_total: T,
    /// The degrees of freedom between the groups, `k - 1`.
    pub df_between: T,
    /// The degrees of freedom within the groups, `N - k`.
    pub df_within: T,
    /// The mean square between the groups.
    pub ms_between: T,
    /// The mean square within the groups.
    pub ms_within: T,
    /// The F statistic `MSB / MSW`.
    pub f: T,
    /// The upper tail of the F distribution with (`df_between`, `df_within`) degrees of freedom.
    pub p_value: T,
    /// `SSB / SST`.
    pub eta_squared: T,
    /// `(SSB - (k - 1) MSW) / (SST + MSW)`.
    pub omega_squared: T,
}

/// The result of the Kruskal-Wallis test.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct KruskalWallisResult<T> {
    /// The statistic H, corrected for ties.
    pub h: T,
    /// The degrees of freedom, `k - 1`.
    pub df: T,
    /// The upper tail of the chi-square distribution with `df` degrees of freedom. The
    /// approximation is poor for groups of fewer than 5 values.
    pub p_value: T,
    /// The divisor `1 - sum(t^3 - t) / (N^3 - N)` over the tie groups of size `t`; 1 without ties.
    pub tie_correction: T,
}

/// Tests whether three or more groups share one mean. Use it as the next step after a two-sample test.
///
/// `SSB = sum n_i (m_i - m)^2` with the grand mean `m`; `SSW = sum_i sum_j (y_ij - m_i)^2`;
/// `df_between = k - 1`, `df_within = N - k`; `F = (SSB / (k - 1)) / (SSW / (N - k))`; the p-value is
/// the upper tail of the F distribution. The groups need `k >= 2`, each `n_i >= 1`, and `N > k`.
/// Does not allocate and does not change the inputs. Number type: sums in `T`, the p-value in `f64`.
///
/// Zero within variance with different means gives `f = infinity` and `p_value = 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] `"groups"`: fewer than 2 groups, an empty group, a value that is not
/// finite, or `N <= k`. [`Error::NoValue`]: all values equal (no variance at all) or a result that
/// is not finite.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::anova::anova_one_way;
/// let r = anova_one_way(&[&[1.0_f64, 2.0, 3.0][..], &[2.0, 3.0, 4.0], &[7.0, 8.0, 9.0]])?;
/// assert_eq!(r.df_between, 2.0);
/// assert_eq!(r.df_within, 6.0);
/// assert!(r.p_value < 0.01);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`anova_one_way_from_summary`], [`kruskal_wallis`]; reading: [One-way analysis of variance](https://en.wikipedia.org/wiki/One-way_analysis_of_variance).
///
/// # References
///
/// Method: `docs/methods/anova.md#anova_one_way`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods, section 7.4.3.3, The ANOVA table and tests of hypotheses about means; locator: section 7.4.3.3; taken from another text; the work itself was not read.
pub fn anova_one_way<T: Float>(groups: &[&[T]]) -> Result<AnovaResult<T>, Error> {
    let k = groups.len();
    if k < 2 {
        return Err(invalid("groups", "needs at least 2 groups"));
    }
    let mut total = 0_usize;
    for g in groups {
        if g.is_empty() {
            return Err(invalid("groups", "a group is empty"));
        }
        check_data("groups", g, 1)?;
        total = total
            .checked_add(g.len())
            .ok_or_else(|| invalid("groups", "has too many values"))?;
    }
    if total <= k {
        return Err(invalid("groups", "needs more values than groups"));
    }
    let n_all = count_of::<T>(total).ok_or_else(|| invalid("groups", "has too many values"))?;
    let shift = groups
        .first()
        .and_then(|g| g.first())
        .copied()
        .unwrap_or(T::ZERO);
    // Grand mean of the shifted values, two passes.
    let mut sum = Sum::new();
    for g in groups {
        for &v in *g {
            sum.add(v - shift);
        }
    }
    let rough = sum.value() / n_all;
    let mut fix = Sum::new();
    for g in groups {
        for &v in *g {
            fix.add(v - shift - rough);
        }
    }
    let grand = rough + fix.value() / n_all;
    let (mut ssb, mut ssw) = (Sum::new(), Sum::new());
    for g in groups {
        let n = count_of::<T>(g.len()).ok_or_else(|| invalid("groups", "has too many values"))?;
        let mut s = Sum::new();
        for &v in *g {
            s.add(v - shift);
        }
        let rough_i = s.value() / n;
        let mut c = Sum::new();
        for &v in *g {
            c.add(v - shift - rough_i);
        }
        let mean_i = rough_i + c.value() / n;
        let mut q = Sum::new();
        for &v in *g {
            let d = v - shift - mean_i;
            q.add(d * d);
        }
        ssw.add(q.value());
        let diff = mean_i - grand;
        ssb.add(n * diff * diff);
    }
    finish_anova(ssb.value(), ssw.value(), k, total)
}

/// Tests whether three or more groups share one mean from their counts, means and standard
/// deviations. Use it when only a table of summaries is at hand.
///
/// `SSW = sum (n_i - 1) s_i^2`; the other equations are those of [`anova_one_way`]. The slices
/// `n`, `mean` and `sd` have equal length `k >= 2`; each `n_i >= 1`; each `sd_i` is finite and
/// at least 0 (it is not used for `n_i = 1`); `N = sum n_i > k`. The units are those of
/// [`anova_one_way`].
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"n"` (fewer than 2 groups, a zero count, `N <= k`), `"mean"` or `"sd"`
/// (a different length, a value that is not finite, a negative `sd`). [`Error::NoValue`]: as for
/// [`anova_one_way`].
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::anova::anova_one_way_from_summary;
/// let r = anova_one_way_from_summary(&[3, 3], &[2.0_f64, 5.0], &[1.0, 1.0])?;
/// assert_eq!(r.ss_within, 4.0);
/// assert_eq!(r.f, 13.5);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`anova_one_way`]; reading: [One-way analysis of variance](https://en.wikipedia.org/wiki/One-way_analysis_of_variance).
///
/// # References
///
/// Method: `docs/methods/anova.md#anova_one_way_from_summary`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods, section 7.4.3.3, The ANOVA table and tests of hypotheses about means; locator: section 7.4.3.3; taken from another text; the work itself was not read.
pub fn anova_one_way_from_summary<T: Float>(
    n: &[usize],
    mean: &[T],
    sd: &[T],
) -> Result<AnovaResult<T>, Error> {
    let k = n.len();
    if k < 2 || n.contains(&0) {
        return Err(invalid("n", "needs at least 2 groups, each with a value"));
    }
    check_data("mean", mean, 1)?;
    if mean.len() != k {
        return Err(invalid("mean", "must have the same length as n"));
    }
    check_data("sd", sd, 1)?;
    if sd.len() != k || sd.iter().any(|&s| s < T::ZERO) {
        return Err(invalid("sd", "must match n in length and be at least 0"));
    }
    let total = n
        .iter()
        .try_fold(0_usize, |a, &s| a.checked_add(s))
        .ok_or_else(|| invalid("n", "sum overflows"))?;
    if total <= k {
        return Err(invalid("n", "needs more values than groups"));
    }
    let n_all = count_of::<T>(total).ok_or_else(|| invalid("n", "has too many values"))?;
    let shift = mean.first().copied().unwrap_or(T::ZERO);
    let weighted = |m: &[T]| -> Result<T, Error> {
        let mut s = Sum::new();
        for (&c, &x) in n.iter().zip(m) {
            let c = count_of::<T>(c).ok_or_else(|| invalid("n", "too large"))?;
            s.add(c * (x - shift));
        }
        Ok(s.value())
    };
    let grand = weighted(mean)? / n_all;
    let (mut ssb, mut ssw) = (Sum::new(), Sum::new());
    for ((&c, &m), &s) in n.iter().zip(mean).zip(sd) {
        let cf = count_of::<T>(c).ok_or_else(|| invalid("n", "too large"))?;
        let diff = (m - shift) - grand;
        ssb.add(cf * diff * diff);
        ssw.add((cf - T::ONE) * s * s);
    }
    finish_anova(ssb.value(), ssw.value(), k, total)
}

fn finish_anova<T: Float>(ssb: T, ssw: T, k: usize, total: usize) -> Result<AnovaResult<T>, Error> {
    let too_big = || invalid("groups", "has too many values for this type");
    let dfb = count_of::<T>(k - 1).ok_or_else(too_big)?;
    let dfw = count_of::<T>(total - k).ok_or_else(too_big)?;
    let ssb = value(ssb)?;
    let ssw = value(ssw)?;
    let sst = value(ssb + ssw)?;
    if sst == T::ZERO {
        return Err(no_value("all values are equal"));
    }
    let msb = ssb / dfb;
    let msw = ssw / dfw;
    let (f, p) = if ssw == T::ZERO {
        (T::INFINITY, 0.0)
    } else {
        let f = msb / msw;
        (f, f_sf(f.to_f64(), dfb.to_f64(), dfw.to_f64())?)
    };
    if !msb.is_finite() || !msw.is_finite() {
        return Err(no_value("the result is not a finite value of the type"));
    }
    Ok(AnovaResult {
        ss_between: ssb,
        ss_within: ssw,
        ss_total: sst,
        df_between: dfb,
        df_within: dfw,
        ms_between: msb,
        ms_within: msw,
        f,
        p_value: T::from_f64(p.clamp(0.0, 1.0)),
        eta_squared: ssb / sst,
        omega_squared: (ssb - dfb * msw) / (sst + msw),
    })
}

/// The upper tail of the F distribution: `I_x(d2/2, d1/2)` with `x = d2 / (d2 + d1 f)`.
fn f_sf(f: f64, d1: f64, d2: f64) -> Result<f64, Error> {
    if f <= 0.0 {
        return Ok(1.0);
    }
    if !f.is_finite() {
        return Ok(0.0);
    }
    let (a, b) = (d2 * 0.5, d1 * 0.5);
    let scale = d2 + d1 * f;
    let (x, y) = (d2 / scale, d1 * f / scale);
    if x < (a + 1.0) / (a + b + 2.0) {
        beta_lower(a, b, x)
    } else {
        Ok(1.0 - beta_lower(b, a, y)?)
    }
}

/// The upper tail of the chi-square distribution: the regularized upper incomplete gamma
/// function `Q(df/2, h/2)`, by its power series below `a + 1` and by its continued fraction above.
fn chi_square_sf(h: f64, df: f64) -> Result<f64, Error> {
    if h <= 0.0 {
        return Ok(1.0);
    }
    if !h.is_finite() {
        return Ok(0.0);
    }
    let (a, x) = (df * 0.5, h * 0.5);
    let prefix = Float::exp(a * Float::ln(x) - x - Float::ln_gamma(a));
    if x < a + 1.0 {
        // P(a, x) = x^a e^-x / Gamma(a) * sum x^n / (a (a + 1) ... (a + n)).
        let (mut term, mut sum, mut den) = (1.0 / a, 1.0 / a, a);
        for _ in 0..100_000 {
            den += 1.0;
            term *= x / den;
            sum += term;
            if term.abs() <= sum.abs() * f64::EPSILON * 0.25 {
                return Ok((1.0 - prefix * sum).clamp(0.0, 1.0));
            }
        }
    } else {
        // Q(a, x) = x^a e^-x / Gamma(a) / (x + 1 - a - 1 (1 - a) / (x + 3 - a - ...)), modified Lentz.
        let tiny = f64::MIN_POSITIVE / f64::EPSILON;
        let mut b = x + 1.0 - a;
        let mut c = 1.0 / tiny;
        let mut d = 1.0 / b;
        let mut frac = d;
        for i in 1..100_000_u32 {
            let i = f64::from(i);
            let an = -i * (i - a);
            b += 2.0;
            d = an * d + b;
            if d.abs() < tiny {
                d = tiny;
            }
            c = b + an / c;
            if c.abs() < tiny {
                c = tiny;
            }
            d = 1.0 / d;
            let delta = d * c;
            frac *= delta;
            if (delta - 1.0).abs() <= 4.0 * f64::EPSILON {
                return Ok((prefix * frac).clamp(0.0, 1.0));
            }
        }
    }
    Err(no_value("incomplete gamma did not converge"))
}

/// The divisor of H without ties, `N (N^2 - 1) / 12`: the sum of squares of the ranks `1..N` about
/// their mean.
fn no_tie_denominator<T: Float>(total: T) -> T {
    total * (total * total - T::ONE) / T::from_f64(12.0)
}

/// `H = (N - 1) sum n_i (Rbar_i - Rbar)^2 / denominator` with `Rbar_i = R_i / n_i` and
/// `Rbar = (N + 1) / 2`; each part is `(n_i, R_i)`. With the denominator of
/// [`no_tie_denominator`] this is `12 / (N (N + 1)) sum R_i^2 / n_i - 3 (N + 1)` written in a
/// mean-centred form.
fn h_statistic<T: Float>(parts: impl Iterator<Item = (usize, T)>, total: T, denominator: T) -> T {
    let mid = (total + T::ONE) * T::HALF;
    let mut acc = Sum::new();
    for (n, r) in parts {
        let nf = count_of::<T>(n).unwrap_or(T::NAN);
        let dev = r / nf - mid;
        acc.add(nf * dev * dev);
    }
    (total - T::ONE) * acc.value() / denominator
}

/// Tests whether three or more groups come from one distribution, by ranks. Use it when the
/// groups are not normal, or for ordinal data.
///
/// All `N` values are ranked together with mid-ranks for ties. With `R_i` the rank sum of group
/// `i`, `Rbar_i = R_i / n_i` and `Rbar = (N + 1) / 2`:
/// `H = (N - 1) sum n_i (Rbar_i - Rbar)^2 / sum (r - Rbar)^2`. Without ties this is the form
/// `12 / (N (N + 1)) sum R_i^2 / n_i - 3 (N + 1)`; with ties it is that form divided by
/// `tie_correction = 1 - sum (t^3 - t) / (N^3 - N)`. The p-value is the upper tail of the chi-square
/// distribution with `k - 1` degrees of freedom; it is a poor approximation for groups of
/// fewer than 5 values.
///
/// `scratch` needs `2 N` elements and `order` needs `N` elements (`N` is the number of values of
/// all groups). The inputs are not changed. Number type: sums in `T`, the p-value in `f64`.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `"groups"` (fewer than 2 groups, an empty group, a value that is not
/// finite), then `"scratch"` or `"order"` too short. [`Error::NoValue`]: all values are equal.
///
/// # Example
///
/// ```
/// use ricemath_descriptive_stats::anova::kruskal_wallis;
/// let g: [&[f64]; 3] = [&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], &[7.0, 8.0, 9.0]];
/// let r = kruskal_wallis(&g, &mut [0.0; 18], &mut [0; 9])?;
/// assert_eq!(r.h, 7.2);
/// assert_eq!(r.tie_correction, 1.0);
/// # Ok::<(), ricemath_descriptive_stats::Error>(())
/// ```
///
/// # See also
/// [`anova_one_way`], [`crate::mann_whitney()`]; reading: [Kruskal-Wallis test](https://en.wikipedia.org/wiki/Kruskal%E2%80%93Wallis_one-way_analysis_of_variance).
///
/// # References
///
/// Method: `docs/methods/anova.md#kruskal_wallis`.
/// - NIST/SEMATECH (n.d.), e-Handbook of Statistical Methods; locator: Section 7.4.1; taken from another text; the work itself was not read.
pub fn kruskal_wallis<T: Float>(
    groups: &[&[T]],
    scratch: &mut [T],
    order: &mut [usize],
) -> Result<KruskalWallisResult<T>, Error> {
    let k = groups.len();
    if k < 2 {
        return Err(invalid("groups", "needs at least 2 groups"));
    }
    let mut total = 0_usize;
    for g in groups {
        if g.is_empty() {
            return Err(invalid("groups", "a group is empty"));
        }
        check_data("groups", g, 1)?;
        total = total
            .checked_add(g.len())
            .ok_or_else(|| invalid("groups", "has too many values"))?;
    }
    let n_all = count_of::<T>(total).ok_or_else(|| invalid("groups", "has too many values"))?;
    let kf = count_of::<T>(k).ok_or_else(|| invalid("groups", "has too many groups"))?;
    check_len("scratch", scratch.len(), 2 * total)?;
    check_len("order", order.len(), total)?;
    let (pooled, ranks) = scratch.split_at_mut(total);
    let ranks = ranks.get_mut(..total).unwrap_or_default();
    let mut at = 0;
    for g in groups {
        pooled
            .get_mut(at..at + g.len())
            .unwrap_or_default()
            .copy_from_slice(g);
        at += g.len();
    }
    rank(pooled, TieMethod::Average, order, ranks)?;
    let mid = (n_all + T::ONE) * T::HALF;
    let mut spread = Sum::new();
    for &r in ranks.iter() {
        let d = r - mid;
        spread.add(d * d);
    }
    let denominator = spread.value();
    if denominator == T::ZERO {
        return Err(no_value("all values are equal"));
    }
    let ranks_ro: &[T] = ranks;
    let mut start = 0;
    let parts = groups.iter().map(|g| {
        let part = ranks_ro.get(start..start + g.len()).unwrap_or_default();
        start += g.len();
        let mut s = Sum::new();
        for &r in part {
            s.add(r);
        }
        (g.len(), s.value())
    });
    let h = value(h_statistic(parts, n_all, denominator))?;
    let df = kf - T::ONE;
    let p = chi_square_sf(h.to_f64(), df.to_f64())?;
    Ok(KruskalWallisResult {
        h,
        df,
        p_value: T::from_f64(p),
        tie_correction: denominator / no_tie_denominator(n_all),
    })
}

#[rustfmt::skip]
#[path = "generated/anova.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{chi_square_sf, h_statistic, no_tie_denominator};

    #[test]
    fn h_from_rank_sums_of_the_handbook_example() {
        // Sizes and rank sums of the handbook example (section 7.4.1), N = 19.
        let parts = [(4_usize, 65.0_f64), (5, 41.5), (5, 17.5), (5, 66.0)];
        let n = 19.0_f64;
        let h = h_statistic(parts.into_iter(), n, no_tie_denominator(n));
        assert!((h - 13.678_421_052_631_577).abs() <= 1e-12 * 13.678_421_052_631_577);
    }

    #[test]
    fn chi_square_handbook_quantile() {
        // The handbook quantile 0.95 with 9 degrees of freedom is 16.919.
        let p = chi_square_sf(16.919, 9.0).unwrap();
        assert!((p - 0.05).abs() < 1e-4);
    }
}
