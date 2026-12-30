//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

// not here: batch_kernel: gives a text that names the kernel of this processor
// not here: force_scalar_kernel: sets a global switch that other tests read, so a test that sets it is a race
use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_descriptive_stats::histogram::*;
use ricemath_descriptive_stats::regression::*;
use ricemath_descriptive_stats::streaming::*;
use ricemath_descriptive_stats::variance_tests::Centre;
use ricemath_descriptive_stats::{
    AdjustMethod, Alternative, Bias, CensoredWeight, Censoring, Error, Method, QuantileType,
    TieMethod, Variances, ZeroMethod, autocorr::*, batch::*, ecdf_tests::*, whole_task::*, *,
};
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Whole numbers: 0, 1, 2, the largest values and -1 as unsigned (the largest value).
const WHOLE: [u64; 7] = [0, 1, 2, u64::MAX / 2, u64::MAX - 1, u64::MAX, 1 << 63];

/// A type with edge values.
trait Edge: Copy + Debug + 'static {
    const ALL: &'static [Self];
}

impl Edge for f64 {
    const ALL: &'static [f64] = &SPECIAL;
}

impl Edge for u64 {
    const ALL: &'static [u64] = &WHOLE;
}

fn size(x: u64) -> usize {
    usize::try_from(x).unwrap_or(usize::MAX)
}

std::thread_local! {
    /// The first fault of each function, in this test.
    static FAULTS: core::cell::RefCell<Vec<String>> = const { core::cell::RefCell::new(Vec::new()) };
}

/// Fails when a function of this test had a fault.
fn report() {
    let faults = FAULTS.with(core::cell::RefCell::take);
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// Runs the call; a panic gives the name of the function.
fn run<X: Debug, R: Debug, E: Debug>(
    name: &str,
    a: &[X],
    nan_result: bool,
    call: impl FnOnce() -> Result<R, E>,
) -> Result<(), String> {
    let result =
        catch_unwind(AssertUnwindSafe(call)).map_err(|_| format!("panic in {name}{a:?}"))?;
    if let Ok(value) = result {
        if format!("{a:?}").contains("NaN") {
            return Err(format!("{name}{a:?}: NaN was accepted"));
        }
        let text = format!("{value:?}");
        if !nan_result && text.contains("NaN") {
            return Err(format!("{name}{a:?} gave {text}"));
        }
    }
    Ok(())
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<X: Edge, const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [X; N],
    call: impl Fn([X; N]) -> Result<R, E>,
    nan_result: bool,
) {
    if let Err(error) = call(good) {
        FAULTS.with(|f| {
            f.borrow_mut()
                .push(format!("{name}: the good input fails: {error:?}"));
        });
        return;
    }
    for i in 0..N {
        for j in i..N {
            for &x in X::ALL {
                for &y in X::ALL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    if let Err(fault) = run(name, &a, nan_result, || call(a)) {
                        FAULTS.with(|f| f.borrow_mut().push(fault));
                        return;
                    }
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call, false);)+
        report();
    };
}

/// The same, for functions whose documentation gives NaN as a result (a permitted result of the function).
macro_rules! sweeps_nan {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call, true);)+
        report();
    };
}

#[test]
fn moments_and_order() {
    sweeps! {
        mean(a = 1.0, b = 2.0, c = 4.0) => mean(&[a, b, c]);
        variance(a = 1.0, b = 2.0, c = 4.0) => variance(&[a, b, c], Bias::Corrected);
        skewness(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => skewness(&[a, b, c, d], Bias::Corrected);
        kurtosis(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 11.0) => kurtosis(&[a, b, c, d, e], Bias::Biased);
        weighted_mean(a = 1.0, b = 2.0, c = 4.0, u = 1.0, v = 2.0, w = 3.0) => weighted_mean(&[a, b, c], &[u, v, w]);
        weighted_variance(a = 1.0, b = 2.0, c = 4.0, u = 1.0, v = 2.0, w = 3.0) => weighted_variance(&[a, b, c], &[u, v, w]);
        weighted_variance_frequency(a = 1.0, b = 2.0, c = 4.0, u = 1.0, v = 2.0, w = 3.0) => weighted_variance_frequency(&[a, b, c], &[u, v, w]);
        weighted_variance_reliability(a = 1.0, b = 2.0, c = 4.0, u = 1.0, v = 2.0, w = 3.0) => weighted_variance_reliability(&[a, b, c], &[u, v, w]);
        sort_values(a = 3.0, b = 2.0, c = 1.0) => { let mut d = [a, b, c]; sort_values(&mut d).map(|()| d) };
        median(a = 3.0, b = 2.0, c = 1.0) => median(&mut [a, b, c]);
        rank(a = 3.0, b = 2.0, c = 2.0) => {
            let (mut o, mut r) = ([0; 3], [0.0; 3]);
            rank(&[a, b, c], TieMethod::Average, &mut o, &mut r).map(|()| r)
        };
        quantile(a = 1.0, b = 2.0, c = 4.0, d = 7.0, p = 0.3) => quantile(&mut [a, b, c, d], p, QuantileType::Type7);
        quantile_sorted(a = 1.0, b = 2.0, c = 4.0, d = 7.0, p = 0.3) => quantile_sorted(&[a, b, c, d], p, QuantileType::Type8);
        iqr(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => iqr(&mut [a, b, c, d], QuantileType::Type6);
        weighted_quantile(a = 1.0, b = 2.0, c = 4.0, u = 1.0, v = 2.0, w = 3.0, p = 0.3) => weighted_quantile(&mut [a, b, c], &mut [u, v, w], p);
        weighted_quantile_sorted(a = 1.0, b = 2.0, c = 4.0, u = 1.0, v = 2.0, w = 3.0, p = 0.3) => weighted_quantile_sorted(&[a, b, c], &[u, v, w], p);
        weighted_median(a = 1.0, b = 2.0, c = 4.0, u = 1.0, v = 2.0, w = 3.0) => weighted_median(&mut [a, b, c], &mut [u, v, w]);
        trimmed_mean(a = 1.0, b = 2.0, c = 4.0, d = 7.0, p = 0.2) => trimmed_mean(&mut [a, b, c, d], p);
        winsorized_mean(a = 1.0, b = 2.0, c = 4.0, d = 7.0, p = 0.2) => winsorized_mean(&mut [a, b, c, d], p);
        hodges_lehmann(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => hodges_lehmann(&[a, b, c, d], &mut [0.0; 10]);
        hodges_lehmann_shift(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => hodges_lehmann_shift(&[a, b], &[c, d], &mut [0.0; 4]);
        mad(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => mad(&mut [a, b, c, d], &mut [0.0; 4]);
        mad_normal(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => mad_normal(&mut [a, b, c, d], &mut [0.0; 4]);
        sn(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => sn(&[a, b, c, d], &mut [0.0; 8]);
        qn(a = 1.0, b = 2.0, c = 4.0, d = 7.0) => qn(&[a, b, c, d], &mut [0.0; 6]);
    }
}

#[test]
fn correlation_and_regression() {
    sweeps! {
        pearson(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0) => pearson(&[a, b, c, d], &[e, f, g, h]);
        pearson_test(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0) => pearson_test(&[a, b, c, d], &[e, f, g, h], Alternative::TwoSided);
        spearman(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0) => spearman(&[a, b, c, d], &[e, f, g, h], &mut [0.0; 12]);
        spearman_test(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0) => spearman_test(&[a, b, c, d], &[e, f, g, h], Alternative::Less, &mut [0.0; 12]);
        kendall_tau_b(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0) => kendall_tau_b(&[a, b, c, d], &[e, f, g, h]);
        kendall_tau_b_merge(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0) => kendall_tau_b_merge(&[a, b, c, d], &[e, f, g, h], &mut [0.0; 12]);
        linear_fit(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0) => linear_fit(&[a, b, c, d], &[e, f, g, h]);
        linear_fit_weighted(a = 1.0, b = 2.0, c = 4.0, e = 1.5, f = 2.0, g = 5.0, u = 1.0, v = 2.0, w = 3.0) => linear_fit_weighted(&[a, b, c], &[e, f, g], &[u, v, w]);
        linear_fit_origin(a = 1.0, b = 2.0, c = 4.0, e = 1.5, f = 2.0, g = 5.0) => linear_fit_origin(&[a, b, c], &[e, f, g]);
        linear_band(a = 1.0, b = 2.0, c = 4.0, e = 1.5, f = 2.0, g = 5.0, at = 2.5, level = 0.95) => linear_band(&[a, b, c], &[e, f, g], at, level);
        poly_fit(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0, m = 1.0) => {
            let (mut w, mut co, mut se) = ([0.0; 200], [0.0; 2], [0.0; 2]);
            poly_fit(&[a, b, c, d], &[e, f, g, h], 1, m, &mut w, &mut co, &mut se).map(|s| (s, co, se))
        };
        multi_fit(a = 1.0, b = 1.0, c = 1.0, d = 1.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0, m = 3.0) => {
            let (mut w, mut co, mut se) = ([0.0; 200], [0.0; 2], [0.0; 2]);
            multi_fit(&[a, 1.0, b, 2.0, c, m, d, 4.5], 2, &[e, f, g, h], &mut w, &mut co, &mut se).map(|s| (s, co, se))
        };
        theil_sen(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 1.5, f = 2.0, g = 5.0, h = 6.0, level = 0.9) => theil_sen(&[a, b, c, d], &[e, f, g, h], level, &mut [0.0; 40]);
    }
    sweeps! {
        fit_work_len(n = 5u64, p = 2u64) => Ok::<_, ()>(fit_work_len(size(n), size(p)));
        theil_sen_work_len(n = 5u64) => Ok::<_, ()>(theil_sen_work_len(size(n)));
        ks_one_sample_work_len(n = 5u64) => Ok::<_, ()>(ks_one_sample_work_len(size(n)));
    }
}

#[test]
fn tests_of_location_and_scale() {
    sweeps! {
        t_test_one_sample(a = 1.0, b = 2.0, c = 4.0, mu = 1.0, cl = 0.95) => t_test_one_sample(&[a, b, c], mu, cl);
        t_test_paired(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5, cl = 0.95) => t_test_paired(&[a, b, c], &[d, e, f], cl);
        t_test_one_sample_from_summary(m = 3.0, sd = 1.0, mu = 1.0, cl = 0.95) => t_test_one_sample_from_summary(m, sd, 5, mu, cl);
        t_test_two_sample(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5, cl = 0.95) => t_test_two_sample(&[a, b, c], &[d, e, f], Variances::Welch, cl);
        t_test_two_sample_from_summary(m1 = 3.0, s1 = 1.0, m2 = 4.0, s2 = 2.0, cl = 0.95) => t_test_two_sample_from_summary(m1, s1, 5, m2, s2, 6, Variances::Pooled, cl);
        cohen_d(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5) => cohen_d(&[a, b, c], &[d, e, f]);
        hedges_g(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5) => hedges_g(&[a, b, c], &[d, e, f]);
        f_test_variances(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5) => f_test_variances(&[a, b, c], &[d, e, f]);
        levene(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5) => levene(&[&[a, b, c], &[d, e, f]], Centre::Median, &mut [0.0; 6]);
        brown_forsythe(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5) => brown_forsythe(&[&[a, b, c], &[d, e, f]], &mut [0.0; 6]);
        bartlett(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5) => bartlett(&[&[a, b, c], &[d, e, f]]);
        bartlett_from_summary(a = 1.0, b = 2.0) => bartlett_from_summary(&[5, 6], &[a, b]);
        anova_one_way(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.0, f = 5.5) => anova_one_way(&[&[a, b, c], &[d, e, f]]);
        anova_one_way_from_summary(a = 1.0, b = 2.0, c = 0.5, d = 1.5) => anova_one_way_from_summary(&[5, 6], &[a, b], &[c, d]);
        kruskal_wallis(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5) => kruskal_wallis(&[&[a, b, c], &[d, e, f]], &mut [0.0; 60], &mut [0; 60]);
        mann_whitney(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5) => mann_whitney(&[a, b, c], &[d, e, f], Alternative::TwoSided, Method::Asymptotic, true, &mut [0.0; 12]);
        wilcoxon(a = 1.0, b = -2.0, c = 4.0, d = 1.5, e = -2.5, f = 5.5) => wilcoxon(&[a, b, c, d, e, f], ZeroMethod::Wilcox, Alternative::TwoSided, Method::Asymptotic, true, &mut [0.0; 18]);
        ratio_of_means(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5, cl = 0.95) => ratio_of_means(&[a, b, c], &[d, e, f], Variances::Welch, cl);
        ratio_of_means_from_summary(m1 = 3.0, s1 = 1.0, m2 = 4.0, s2 = 2.0, cl = 0.95) => ratio_of_means_from_summary(m1, s1, 5, m2, s2, 6, Variances::Welch, cl);
        ratio_of_means_paired(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5, cl = 0.95) => ratio_of_means_paired(&[a, b, c], &[d, e, f], cl);
        describe_sample(a = 1.0, b = 2.0, c = 4.0, d = 7.0, cl = 0.95) => describe_sample(&[a, b, c, d], cl, &mut [0.0; 40]);
        compare_two_groups(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5, cl = 0.95) => compare_two_groups(&[a, b, c], &[d, e, f], cl);
        compare_paired(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5, cl = 0.95) => compare_paired(&[a, b, c], &[d, e, f], cl);
    }
}

#[test]
fn p_values_and_distribution_tests() {
    sweeps! {
        p_adjust(a = 0.01, b = 0.03, c = 0.2) => { let (mut o, mut w) = ([0.0; 3], [0; 3]); p_adjust(&[a, b, c], AdjustMethod::Holm, &mut o, &mut w).map(|()| o) };
        reject(a = 0.01, b = 0.03, c = 0.2, al = 0.05) => { let (mut o, mut w) = ([false; 3], [0; 3]); reject(&[a, b, c], al, AdjustMethod::BenjaminiHochberg, &mut o, &mut w).map(|k| (k, o)) };
    }
}

#[test]
fn distribution_functions() {
    sweeps! {
        kolmogorov_sf(x = 0.7) => kolmogorov_sf(x);
        kuiper_sf(x = 0.7) => kuiper_sf(x);
        kolmogorov_exact_sf(d = 0.4) => kolmogorov_exact_sf(5, d, &mut [0.0; 400]);
    }
}

#[test]
fn ks_one_edges() {
    sweeps! {
        ks_one_sample(a = 0.1, b = 0.4, c = 0.9) => ks_one_sample(&mut [a, b, c], Method::Asymptotic, &mut [0.0; 20]);
        ks_two_sample(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5) => ks_two_sample(&[a, b, c], &[d, e, f], Method::Exact, &mut [0.0; 40]);
        kuiper_one_sample(a = 0.1, b = 0.4, c = 0.9) => kuiper_one_sample(&mut [a, b, c]);
        kuiper_two_sample(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5) => kuiper_two_sample(&[a, b, c], &[d, e, f], &mut [0.0; 40]);
    }
}

#[test]
fn ad_sf_edges() {
    sweeps! {
        anderson_darling_sf(x = 0.7) => anderson_darling_sf(x, 1);
    }
}

#[test]
fn ad_part_0() {
    sweeps! {
        anderson_darling_sf_at_x(x = 0.7) => anderson_darling_sf_at(x, 2, 0.5);
        anderson_darling_sf_at_c(c = 0.5) => anderson_darling_sf_at(0.7, 2, c);
    }
}

#[test]
fn ad_part_1() {
    sweeps! {
        anderson_darling_one_sample(a = 0.1, b = 0.4, c = 0.9) => anderson_darling_one_sample(&mut [a, b, c]);
    }
}

#[test]
fn ad_part_2() {
    sweeps! {
        anderson_darling_k_sample(a = 1.0, b = 2.0, c = 4.0, d = 1.5, e = 2.5, f = 5.5) => anderson_darling_k_sample(&[a, b, c, d, e, f], &[3, 3], &mut [0.0; 40]);
    }
}

#[test]
fn chi_edges() {
    sweeps! {
        fisher_odds_ratio_interval(cl = 0.95) => fisher_odds_ratio_interval([[3, 1], [2, 4]], cl, Alternative::TwoSided);
        chi_square_gof(a = 5.0, b = 6.0, c = 7.0) => chi_square_gof(&[5, 6, 7], &[a, b, c], 0);
        g_test_gof(a = 5.0, b = 6.0, c = 7.0) => g_test_gof(&[5, 6, 7], &[a, b, c], 0);
    }
}

#[test]
fn censored_edges() {
    sweeps! {
        kaplan_meier_at(t = 2.0, a = 1.0, b = 3.0, c = 0.5, d = 0.9) => kaplan_meier_at(t, &[a, b], &[c, d], 0.0);
        kaplan_meier_quantile(p = 0.5, a = 1.0, b = 3.0, c = 0.5, d = 0.9) => kaplan_meier_quantile(p, &[a, b], &[c, d], 0.0);
        kaplan_meier_interval(c = 0.5, v = 0.02, l = 0.95) => kaplan_meier_interval(c, v, Censoring::Right, l);
        kaplan_meier(a = 1.0, b = 3.0, c = 4.0, d = 6.0) => {
            let (mut o, mut v, mut f, mut s) = ([0; 4], [0.0; 4], [0.0; 4], [0.0; 4]);
            kaplan_meier(&[a, b, c, d], &[true, false, true, true], Censoring::Right, &mut o, &mut v, &mut f, &mut s).map(|k| (k, v, f, s))
        };
        kaplan_meier_mean(a = 1.0, b = 3.0, c = 4.0, d = 6.0) => kaplan_meier_mean(&[a, b, c, d], &[true, false, true, true], Censoring::Right, &mut [0; 4]);
        logrank_test(a = 1.0, b = 3.0, c = 4.0, d = 6.0, e = 2.0, f = 5.0) => logrank_test(&[a, b, c], &[true, false, true], &[d, e, f], &[true, true, false], Censoring::Right, CensoredWeight::Logrank, Alternative::TwoSided, &mut [0; 6]);
        generalized_kendall(a = 1.0, b = 3.0, c = 4.0, d = 6.0, e = 2.0, f = 5.0) => generalized_kendall(&[a, b, c], &[true, false, true], Censoring::Right, &[d, e, f], &[true, true, false], Censoring::Right, Alternative::TwoSided);
    }
}

#[test]
fn whole_number_arguments() {
    sweeps! {
        chi_square_independence(a = 5u64, b = 6u64, c = 7u64, d = 9u64, r = 2u64) => chi_square_independence::<f64>(&[a, b, c, d], size(r), 2, true);
        expected_counts(a = 5u64, b = 6u64, c = 7u64, d = 9u64, r = 2u64) => { let mut o = [0.0; 4]; expected_counts(&[a, b, c, d], size(r), 2, &mut o).map(|()| o) };
        chi_square_gof_uniform(a = 5u64, b = 6u64, c = 7u64) => chi_square_gof_uniform::<f64>(&[a, b, c]);
        g_test_independence(a = 5u64, b = 6u64, c = 7u64, d = 9u64, r = 2u64) => g_test_independence::<f64>(&[a, b, c, d], size(r), 2);
        cramers_v(a = 5u64, b = 6u64, c = 7u64, d = 9u64, r = 2u64) => cramers_v::<f64>(&[a, b, c, d], size(r), 2);
        phi_coefficient(a = 5u64, b = 6u64, c = 7u64, d = 9u64) => phi_coefficient::<f64>(a, b, c, d);
        mcnemar(b = 5u64, c = 7u64) => mcnemar::<f64>(b, c, true);
        mcnemar_exact(b = 5u64, c = 7u64) => mcnemar::<f64>(b, c, false);
        fisher_odds_ratio_interval_counts(a = 3u64, b = 1u64, c = 2u64, d = 4u64) => fisher_odds_ratio_interval::<f64>([[a, b], [c, d]], 0.95, Alternative::Less);
        autocovariance_biased(lag = 2u64, n = 6u64) => { let mut o = [0.0; 3]; autocovariance_biased(&[1.0, 2.0, 4.0, 3.0, 5.0, 4.5][..size(n).min(6)], size(lag), &mut o).map(|()| o) };
        autocovariance_unbiased(lag = 2u64, n = 6u64) => { let mut o = [0.0; 3]; autocovariance_unbiased(&[1.0, 2.0, 4.0, 3.0, 5.0, 4.5][..size(n).min(6)], size(lag), &mut o).map(|()| o) };
        autocorrelation_biased(lag = 2u64, n = 6u64) => { let mut o = [0.0; 3]; autocorrelation_biased(&[1.0, 2.0, 4.0, 3.0, 5.0, 4.5][..size(n).min(6)], size(lag), &mut o).map(|()| o) };
        autocorrelation_unbiased(lag = 2u64, n = 6u64) => { let mut o = [0.0; 3]; autocorrelation_unbiased(&[1.0, 2.0, 4.0, 3.0, 5.0, 4.5][..size(n).min(6)], size(lag), &mut o).map(|()| o) };
        ljung_box(lag = 2u64) => ljung_box(&[1.0, 2.0, 4.0, 3.0, 5.0, 4.5], size(lag));
        mean_batch(row = 2u64) => { let mut o = [Ok(0.0), Ok(0.0)]; mean_batch(&[1.0, 2.0, 4.0, 3.0], size(row), &mut o).map(|()| o) };
        weighted_mean_batch(row = 2u64) => { let mut o = [Ok(0.0), Ok(0.0)]; weighted_mean_batch(&[1.0, 2.0, 4.0, 3.0], &[1.0, 2.0, 1.0, 1.0], size(row), &mut o).map(|()| o) };
        pearson_batch(row = 2u64) => { let mut o = [Ok(0.0), Ok(0.0)]; pearson_batch(&[1.0, 2.0, 4.0, 3.0], &[2.0, 1.0, 4.0, 5.0], size(row), &mut o).map(|()| o) };
        histogram_counts(bins = 3u64) => { let mut c = [0usize; 3]; histogram_counts(&[0.5, 1.5, 2.5], &[0.0, 1.0, 2.0, 3.0][..=size(bins).min(3)], &mut c) };
        histogram_equal_counts(bins = 3u64) => { let mut c = [0usize; 3]; histogram_equal_counts(&[0.5, 1.5, 2.5], 0.0, 3.0, size(bins), &mut c) };
        histogram_equal_density(bins = 3u64) => { let (mut c, mut d) = ([0usize; 3], [0.0; 3]); histogram_equal_density(&[0.5, 1.5, 2.5], 0.0, 3.0, size(bins), &mut c, &mut d).map(|()| d) };
        anderson_darling_sf_copies(k = 2u64) => anderson_darling_sf(0.7_f64, size(k));
        anderson_darling_sf_at_copies(k = 2u64) => anderson_darling_sf_at(0.7_f64, size(k), 0.5);
        kolmogorov_exact_sf_len(n = 5u64) => kolmogorov_exact_sf(size(n), 0.4_f64, &mut [0.0; 400]);
        ks_one_sample_scratch(n = 5u64) => Ok::<_, ()>(ks_one_sample_work_len(size(n)));
        poly_fit_degree(deg = 1u64) => { let (mut co, mut se) = ([0.0; 2], [0.0; 2]); poly_fit(&[1.0, 2.0, 4.0, 7.0], &[1.5, 2.0, 5.0, 6.0], size(deg), 1.0_f64, &mut [0.0; 200], &mut co, &mut se).map(|s| (s, co, se)) };
        multi_fit_columns(col = 2u64) => { let (mut co, mut se) = ([0.0; 2], [0.0; 2]); multi_fit(&[1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 4.5], size(col), &[1.5, 2.0, 5.0, 6.0], &mut [0.0; 200], &mut co, &mut se).map(|s| (s, co, se)) };
        anova_summary_n(a = 5u64, b = 6u64) => anova_one_way_from_summary(&[a, b].map(size), &[1.0, 2.0], &[0.5, 1.5]);
        bartlett_summary_n(a = 5u64, b = 6u64) => bartlett_from_summary(&[a, b].map(size), &[1.0, 2.0]);
        t_summary_n(n = 5u64) => t_test_one_sample_from_summary(3.0, 1.0, size(n), 1.0, 0.95);
        t2_summary_n(a = 5u64, b = 6u64) => t_test_two_sample_from_summary(3.0, 1.0, size(a), 4.0, 2.0, size(b), Variances::Welch, 0.95);
        ratio_summary_n(a = 5u64, b = 6u64) => ratio_of_means_from_summary(3.0, 1.0, size(a), 4.0, 2.0, size(b), Variances::Welch, 0.95);
        anderson_k_sizes(a = 3u64, b = 3u64) => anderson_darling_k_sample(&[1.0, 2.0, 4.0, 1.5, 2.5, 5.5], &[a, b].map(size), &mut [0.0; 40]);
    }
}

#[test]
fn documented_nan_results() {
    // The statistic of `fisher_exact` is NaN when both products of the table are 0, and the odds ratio has no value
    // when the margins fix the cell: the documentation of each function says so.
    sweeps_nan! {
        fisher_exact(a = 3u64, b = 1u64, c = 2u64, d = 4u64) => fisher_exact::<f64>([[a, b], [c, d]], Alternative::TwoSided);
        fisher_conditional_odds_ratio(a = 3u64, b = 1u64, c = 2u64, d = 4u64) => fisher_conditional_odds_ratio::<f64>([[a, b], [c, d]]);
    }
}

#[test]
fn streaming_types() {
    sweeps! {
        running_moments(a = 1.0, b = 2.0, c = 4.5) => {
            let mut m = RunningMoments::<f64>::new();
            let mut n = RunningMoments::<f64>::new();
            m.push(a)?;
            m.push_slice(&[b, c])?;
            n.push(c)?;
            n.push(b)?;
            m.merge(&n)?;
            let k = m.push_slice_skipping(&[a, f64::NAN])?;
            Ok::<_, Error>((m.count(), m.mean()?, m.variance()?, m.variance_population()?, m.standard_deviation()?, m.standard_error()?, m.skewness(Bias::Corrected)?, m.kurtosis(Bias::Biased)?, m.min()?, m.max()?, k))
        };
        running_weighted(a = 1.0, b = 2.0, w = 1.5, v = 2.5) => {
            let mut m = RunningWeighted::<f64>::new();
            let mut n = RunningWeighted::<f64>::new();
            m.push(a, w)?;
            m.push(b, v)?;
            n.push(b, w)?;
            m.merge(&n)?;
            let k = m.push_slice_skipping(&[a, b], &[w, f64::NAN])?;
            Ok::<_, Error>((m.count(), m.sum_of_weights(), m.mean()?, m.variance()?, k))
        };
        running_covariance(a = 1.0, b = 2.0, c = 4.5, d = 3.0) => {
            let mut m = RunningCovariance::<f64>::new();
            let mut n = RunningCovariance::<f64>::new();
            m.push(a, b)?;
            m.push(c, d)?;
            m.push(b, d)?;
            n.push(c, a)?;
            m.merge(&n)?;
            let k = m.push_slice_skipping(&[a, b], &[c, f64::NAN])?;
            Ok::<_, Error>((m.count(), m.covariance()?, m.correlation()?, m.slope()?, m.intercept()?, k))
        };
        exponential_moments(alpha = 0.3, a = 1.0, b = 2.0) => {
            let mut m = ExponentialMoments::<f64>::new(alpha)?;
            m.push(a)?;
            m.push(b)?;
            let k = m.push_slice_skipping(&[a, f64::NAN])?;
            Ok::<_, Error>((m.count(), m.mean()?, m.variance()?, m.standard_deviation()?, k))
        };
        running_histogram(a = 0.5, b = 1.5, q = 0.5) => {
            let mut c = [0u64; 3];
            let mut h = RunningHistogram::new(&[0.0, 1.0, 2.0, 3.0], &mut c)?;
            h.push(a)?;
            h.push_slice(&[b, 2.5])?;
            let k = h.push_slice_skipping(&[a, f64::NAN])?;
            let mut d = [0.0; 3];
            h.density(&mut d)?;
            Ok::<_, Error>((h.count(), h.below(), h.above(), h.counts().to_vec(), d, h.quantile_bins(q)?, k))
        };
        running_histogram_edges(a = 0.0, b = 1.0, c = 2.0, d = 3.0) => {
            let mut c1 = [0u64; 3];
            RunningHistogram::new(&[a, b, c, d], &mut c1).map(|h| h.count())
        };
        quantile_sketch(rel = 0.01, min = 1.0e-6, a = 0.5, q = 0.5) => {
            let (mut p, mut n) = (vec![0u64; 4096], vec![0u64; 4096]);
            let mut s = QuantileSketch::new(rel, min, &mut p[..], &mut n[..])?;
            s.push(a)?;
            s.push_slice(&[a, -a])?;
            let k = s.push_slice_skipping(&[a, f64::NAN])?;
            Ok::<_, Error>((s.count(), s.relative_error(), s.covered_range()?, s.outside_count(), s.quantile(q)?, k))
        };
    }
}

#[test]
fn streaming_histograms() {
    sweeps! {
        histogram_functions(a = 0.5, b = 1.5, c = 2.5, lo = 0.0, hi = 3.0) => {
            let (mut k, mut d) = ([0usize; 3], [0.0; 3]);
            let one = histogram_equal_counts(&[a, b, c], lo, hi, 3, &mut k)?;
            histogram_equal_density(&[a, b, c], lo, hi, 3, &mut k, &mut d)?;
            Ok::<_, Error>((one, k, d))
        };
        histogram_edges(a = 0.5, b = 1.5, c = 2.5, e0 = 0.0, e1 = 1.0, e2 = 2.0, e3 = 3.0) => {
            let (mut k, mut d, mut s, mut s2) = ([0usize; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
            let edges = [e0, e1, e2, e3];
            let one = histogram_counts(&[a, b, c], &edges, &mut k)?;
            histogram_density(&[a, b, c], &edges, &mut k, &mut d)?;
            let two = histogram_weighted(&[a, b, c], &[1.0, 2.0, 3.0], &edges, &mut s)?;
            histogram_weighted_density(&[a, b, c], &[1.0, 2.0, 3.0], &edges, &mut s2)?;
            Ok::<_, Error>((one, k, d, two, s, s2))
        };
        bin_widths(a = 1.0, b = 2.0, c = 4.0, d = 7.0, e = 3.0) => {
            let v = [a, b, c, d, e];
            let one = bin_width_sturges(&v)?;
            let two = bin_width_scott(&v)?;
            let three = bin_width_freedman_diaconis(&mut v.clone())?;
            let four = bandwidth_scott(&v)?;
            let five = bandwidth_silverman(&v)?;
            Ok::<_, Error>((one, two, three, four, five))
        };
        kde(a = 1.0, b = 2.0, c = 4.0, h = 0.5, at = 2.0) => {
            let one = kde_gaussian(&[a, b, c], h, at)?;
            let two = kde_gaussian_cdf(&[a, b, c], h, at)?;
            Ok::<_, Error>((one, two))
        };
    }
}

#[test]
fn quantile_type_numbers() {
    for n in 0..12 {
        let _ = catch_unwind(|| QuantileType::from_number(n))
            .unwrap_or_else(|_| panic!("panic in from_number({n})"));
    }
    for kind in [QuantileType::Type1, QuantileType::Type9] {
        let _ = kind.number();
    }
}

#[test]
fn empty_lists_and_wrong_lengths() {
    let none: [f64; 0] = [];
    let call = |name: &str, f: &dyn Fn() -> Result<f64, Error>| {
        if let Err(fault) = run(name, &none, false, f) {
            FAULTS.with(|v| v.borrow_mut().push(fault));
        }
    };
    call("mean", &|| mean(&none));
    call("variance", &|| variance(&none, Bias::Corrected));
    call("median", &|| median(&mut []));
    call("quantile", &|| quantile(&mut [], 0.5, QuantileType::Type7));
    call("pearson", &|| pearson(&[1.0, 2.0], &[1.0]));
    call("weighted_mean", &|| weighted_mean(&[1.0, 2.0], &[1.0]));
    call("trimmed_mean", &|| trimmed_mean(&mut [], 0.1));
    call("hodges_lehmann", &|| hodges_lehmann(&[1.0, 2.0], &mut []));
    call("mad", &|| mad(&mut [1.0, 2.0], &mut []));
    call("sn", &|| sn(&[1.0, 2.0, 3.0], &mut [0.0]));
    call("qn", &|| qn(&[1.0, 2.0, 3.0], &mut []));
    call("spearman", &|| {
        spearman(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0], &mut [])
    });
    call("kendall_tau_b", &|| kendall_tau_b(&[1.0, 2.0, 3.0], &[1.0]));
    call("kendall_tau_b_merge", &|| {
        kendall_tau_b_merge(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0], &mut [])
    });
    call("linear_fit", &|| {
        linear_fit(&[1.0, 2.0, 3.0], &[1.0]).map(|f| f.slope)
    });
    call("theil_sen", &|| {
        theil_sen(&[1.0, 2.0, 3.0], &[1.0, 2.0, 3.0], 0.9, &mut []).map(|f| f.slope)
    });
    call("t_test_one_sample", &|| {
        t_test_one_sample(&[], 0.0, 0.95).map(|r| r.statistic)
    });
    call("hodges_lehmann_shift", &|| {
        hodges_lehmann_shift(&[1.0], &[], &mut [])
    });
    call("weighted_quantile", &|| {
        weighted_quantile(&mut [1.0, 2.0], &mut [1.0], 0.5)
    });
    call("iqr", &|| iqr(&mut [], QuantileType::Type7));
    call("ljung_box", &|| ljung_box(&[], 1));
    call("rank", &|| {
        rank(&[1.0, 2.0], TieMethod::Min, &mut [], &mut []).map(|()| 0.0)
    });
    call("p_adjust", &|| {
        p_adjust(&[0.5], AdjustMethod::Holm, &mut [], &mut []).map(|()| 0.0)
    });
    call("kaplan_meier_mean", &|| {
        kaplan_meier_mean(&[1.0], &[], Censoring::Right, &mut []).map(|_| 0.0)
    });
    call("anova_one_way", &|| anova_one_way(&[]).map(|r| r.f));
    call("levene", &|| {
        levene(&[&[1.0]], Centre::Mean, &mut []).map(|r| r.statistic)
    });
    call("bartlett", &|| {
        bartlett(&[&[1.0], &[]]).map(|r| r.statistic)
    });
    call("mann_whitney", &|| {
        mann_whitney(
            &[],
            &[1.0],
            Alternative::Less,
            Method::Exact,
            false,
            &mut [],
        )
        .map(|r| r.statistic)
    });
    call("wilcoxon", &|| {
        wilcoxon(
            &[],
            ZeroMethod::Pratt,
            Alternative::Less,
            Method::Exact,
            false,
            &mut [],
        )
        .map(|r| r.statistic)
    });
    report();
}
