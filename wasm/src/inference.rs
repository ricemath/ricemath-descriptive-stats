//! Numbered calls 93 to 107: t tests, effect sizes, one-way ANOVA, Kruskal-Wallis and variance tests.
//! Every argument is an f64; counts and codes are whole numbers stored as f64. A group list is the group
//! count, then the sizes, then all values one after the other.
use super::more::{Args, bad, conv, zeros};
use super::{Fault, Params, choice};
use ricemath_descriptive_stats::variance_tests::Centre;
use ricemath_descriptive_stats::{Error, Float, TTestResult, Variances};
use ricemath_descriptive_stats_capi as capi;

/// First public number handled here.
pub(crate) const FIRST: u32 = 93;
/// Names of the public numbers 93 to 107 in order.
pub(crate) const NAMES: [&core::ffi::CStr; 15] = [
    c"t_test_one_sample",
    c"t_test_two_sample",
    c"t_test_paired",
    c"t_test_one_sample_from_summary",
    c"t_test_two_sample_from_summary",
    c"cohen_d",
    c"hedges_g",
    c"anova_one_way",
    c"anova_one_way_from_summary",
    c"kruskal_wallis",
    c"f_test_variances",
    c"levene",
    c"brown_forsythe",
    c"bartlett",
    c"bartlett_from_summary",
];
const VARS: [Variances; 2] = [Variances::Pooled, Variances::Welch];
const PARAMS: Params = &[
    &["x", "groups", "n", "mean", "mean1"],
    &["y", "sd", "sd1", "variance"],
    &["variances", "mu0"],
    &["confidence"],
];

fn core<R>(r: Result<R, Error>) -> Result<R, Fault> {
    r.map_err(|e| Fault::Core(capi::fault_of(&e, PARAMS)))
}

fn push_t<T: Float>(out: &mut Vec<f64>, r: TTestResult<T>) {
    out.extend(
        [
            r.statistic,
            r.df,
            r.p_two_sided,
            r.p_less,
            r.p_greater,
            r.estimate,
            r.standard_error,
            r.ci_low,
            r.ci_high,
        ]
        .map(Float::to_f64),
    );
}

/// Read the group list: count, sizes, then the values. Returns the flat values and the sizes.
fn groups<T: Float>(a: &mut Args<'_>) -> Result<(Vec<T>, Vec<usize>), Fault> {
    let k = a.len()?;
    let mut sizes = Vec::new();
    for _ in 0..k {
        sizes.push(a.len()?);
    }
    let total = sizes
        .iter()
        .try_fold(0_usize, |s, v| s.checked_add(*v))
        .ok_or(Fault::BadCall("sizes overflow"))?;
    Ok((conv::<T>(a.slice(total)?), sizes))
}

fn split<'a, T>(flat: &'a [T], sizes: &[usize]) -> Vec<&'a [T]> {
    let mut rest = flat;
    sizes
        .iter()
        .map(|n| {
            let (g, r) = rest.split_at(*n);
            rest = r;
            g
        })
        .collect()
}
/// Run the t-test and effect-size calls (0 to 6) on the packed arguments.
fn call_t_tests<T: Float>(function: u32, mut a: Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_descriptive_stats as rm;
    let one = |a: &mut Args<'_>| a.one().map(T::from_f64);
    match function {
        0 => {
            let n = a.len()?;
            let x = conv::<T>(a.slice(n)?);
            let mu = one(&mut a)?;
            let c = one(&mut a)?;
            a.done()?;
            push_t(out, core(rm::t_test_one_sample::<T>(&x, mu, c))?);
        }
        1 | 2 | 5 | 6 => {
            let n = a.len()?;
            let x = conv::<T>(a.slice(n)?);
            let m = a.len()?;
            let y = conv::<T>(a.slice(m)?);
            if function == 5 || function == 6 {
                a.done()?;
                out.push(
                    core(if function == 5 {
                        rm::cohen_d::<T>(&x, &y)
                    } else {
                        rm::hedges_g::<T>(&x, &y)
                    })?
                    .to_f64(),
                );
            } else if function == 1 {
                let v = choice(a.one()?, &VARS, "variances", PARAMS)?;
                let c = one(&mut a)?;
                a.done()?;
                push_t(out, core(rm::t_test_two_sample::<T>(&x, &y, v, c))?);
            } else {
                let c = one(&mut a)?;
                a.done()?;
                push_t(out, core(rm::t_test_paired::<T>(&x, &y, c))?);
            }
        }
        3 => {
            let (m, s) = (one(&mut a)?, one(&mut a)?);
            let n = a.len()?;
            let (mu, c) = (one(&mut a)?, one(&mut a)?);
            a.done()?;
            push_t(
                out,
                core(rm::t_test_one_sample_from_summary::<T>(m, s, n, mu, c))?,
            );
        }
        4 => {
            let (m1, s1) = (one(&mut a)?, one(&mut a)?);
            let n1 = a.len()?;
            let (m2, s2) = (one(&mut a)?, one(&mut a)?);
            let n2 = a.len()?;
            let v = choice(a.one()?, &VARS, "variances", PARAMS)?;
            let c = one(&mut a)?;
            a.done()?;
            push_t(
                out,
                core(rm::t_test_two_sample_from_summary::<T>(
                    m1, s1, n1, m2, s2, n2, v, c,
                ))?,
            );
        }
        _ => return bad("unknown function"),
    }
    Ok(())
}

/// Push the 11 fields of a one-way ANOVA result.
fn push_anova<T: Float>(out: &mut Vec<f64>, r: &ricemath_descriptive_stats::anova::AnovaResult<T>) {
    out.extend(
        [
            r.ss_between,
            r.ss_within,
            r.ss_total,
            r.df_between,
            r.df_within,
            r.ms_between,
            r.ms_within,
            r.f,
            r.p_value,
            r.eta_squared,
            r.omega_squared,
        ]
        .map(Float::to_f64),
    );
}

/// Levene (11) or Brown-Forsythe (12) on grouped arguments.
fn call_spread<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_descriptive_stats as rm;
    let one = |a: &mut Args<'_>| a.one().map(T::from_f64);
    let (flat, sizes) = groups::<T>(a)?;
    let mut work = zeros::<T>(flat.len())?;
    let g = split(&flat, &sizes);
    let r = if function == 12 {
        a.done()?;
        core(rm::variance_tests::brown_forsythe::<T>(&g, &mut work))?
    } else {
        let code = a.one()?;
        let trim = one(a)?;
        a.done()?;
        let centre = match choice(code, &[0_u8, 1, 2], "centre", PARAMS)? {
            0 => Centre::Mean,
            1 => Centre::Median,
            _ => Centre::Trimmed(trim),
        };
        core(rm::variance_tests::levene::<T>(&g, centre, &mut work))?
    };
    out.extend([r.statistic, r.df1, r.df2, r.p].map(Float::to_f64));
    Ok(())
}

/// Run the variance-analysis calls (7 to 14) on the packed arguments.
fn call_groups<T: Float>(function: u32, mut a: Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    use ricemath_descriptive_stats as rm;
    match function {
        7 => {
            let (flat, sizes) = groups::<T>(&mut a)?;
            a.done()?;
            let r = core(rm::anova_one_way::<T>(&split(&flat, &sizes)))?;
            push_anova(out, &r);
        }
        8 => {
            let k = a.len()?;
            let mut n = Vec::new();
            for _ in 0..k {
                n.push(a.len()?);
            }
            let mean = conv::<T>(a.slice(k)?);
            let sd = conv::<T>(a.slice(k)?);
            a.done()?;
            let r = core(rm::anova_one_way_from_summary::<T>(&n, &mean, &sd))?;
            push_anova(out, &r);
        }
        9 => {
            let (flat, sizes) = groups::<T>(&mut a)?;
            a.done()?;
            let total = flat.len();
            let mut scratch = zeros::<T>(total.saturating_mul(2))?;
            let mut order = vec![0_usize; total];
            let r = core(rm::kruskal_wallis::<T>(
                &split(&flat, &sizes),
                &mut scratch,
                &mut order,
            ))?;
            out.extend([r.h, r.df, r.p_value, r.tie_correction].map(Float::to_f64));
        }
        10 => {
            let n = a.len()?;
            let x = conv::<T>(a.slice(n)?);
            let m = a.len()?;
            let y = conv::<T>(a.slice(m)?);
            a.done()?;
            let r = core(rm::f_test_variances::<T>(&x, &y))?;
            out.extend(
                [
                    r.statistic,
                    r.df1,
                    r.df2,
                    r.p_less,
                    r.p_greater,
                    r.p_two_sided,
                ]
                .map(Float::to_f64),
            );
        }
        11 | 12 => call_spread::<T>(function, &mut a, out)?,
        13 => {
            let (flat, sizes) = groups::<T>(&mut a)?;
            a.done()?;
            let r = core(rm::variance_tests::bartlett::<T>(&split(&flat, &sizes)))?;
            out.extend([r.statistic, r.df, r.p].map(Float::to_f64));
        }
        14 => {
            let k = a.len()?;
            let mut n = Vec::new();
            for _ in 0..k {
                n.push(a.len()?);
            }
            let v = conv::<T>(a.slice(k)?);
            a.done()?;
            let r = core(rm::variance_tests::bartlett_from_summary::<T>(&n, &v))?;
            out.extend([r.statistic, r.df, r.p].map(Float::to_f64));
        }
        _ => return bad("unknown function"),
    }
    Ok(())
}

/// Run number `function` (0 to 14 here; public 93 to 107) on the packed arguments.
///
/// # Errors
/// Returns `Fault::BadCall` for a malformed argument list and `Fault::Core` for a core error.
pub(crate) fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let a = Args { rest: args };
    match function {
        0..=6 => call_t_tests::<T>(function, a, out),
        7..=14 => call_groups::<T>(function, a, out),
        _ => bad("unknown function"),
    }
}
