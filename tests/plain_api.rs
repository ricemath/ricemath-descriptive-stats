//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

// not here: batch_kernel: gives a text that names the kernel of this processor
// not here: force_scalar_kernel: sets a global switch that other tests read, so a test that sets it is a race
use core::fmt::Debug;
use ricemath_descriptive_stats::histogram::*;
use ricemath_descriptive_stats::regression::*;
use ricemath_descriptive_stats::streaming::*;
use ricemath_descriptive_stats::variance_tests::Centre;
use ricemath_descriptive_stats::{
    AdjustMethod, Alternative, Bias, CensoredWeight, Censoring, Method, QuantileType, TieMethod,
    Variances, ZeroMethod, autocorr::*, batch::*, ecdf_tests::*, whole_task::*, *,
};
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

/// The streaming types: the methods `RunningMoments::*`, `RunningWeighted::*`, `RunningCovariance::*`,
/// `ExponentialMoments::*`, `QuantileType::from_number` and `QuantileType::number` of the register.
fn running_moments() -> impl Debug {
    let mut m = RunningMoments::<f64>::new();
    let mut n = RunningMoments::<f64>::new();
    m.push_slice(&[1.3, 2.7, 4.1]).unwrap();
    n.push(7.9).unwrap();
    m.merge(&n).unwrap();
    (
        m.count(),
        m.mean(),
        m.variance(),
        m.variance_population(),
        m.standard_deviation(),
        m.standard_error(),
        m.skewness(Bias::Corrected),
        m.kurtosis(Bias::Biased),
        m.min(),
        m.max(),
    )
}

fn running_weighted() -> impl Debug {
    let mut m = RunningWeighted::<f64>::new();
    m.push(1.3, 0.7).unwrap();
    m.push(2.7, 1.9).unwrap();
    (m.count(), m.sum_of_weights(), m.mean(), m.variance())
}

fn running_covariance() -> impl Debug {
    let mut m = RunningCovariance::<f64>::new();
    for (x, y) in [(1.3, 1.9), (2.7, 2.2), (4.1, 5.3), (7.9, 6.1)] {
        m.push(x, y).unwrap();
    }
    (
        m.count(),
        m.covariance(),
        m.correlation(),
        m.slope(),
        m.intercept(),
    )
}

fn exponential_moments() -> impl Debug {
    let mut m = ExponentialMoments::<f64>::new(0.3).unwrap();
    for x in [1.3, 2.7, 4.1] {
        m.push(x).unwrap();
    }
    (m.count(), m.mean(), m.variance(), m.standard_deviation())
}

fn running_histogram() -> impl Debug {
    let mut c = [0u64; 3];
    let mut h = RunningHistogram::new(&[0.0, 1.0, 2.0, 3.0], &mut c).unwrap();
    h.push_slice(&[0.3, 1.7, 2.9, 2.2]).unwrap();
    let mut d = [0.0; 3];
    h.density(&mut d).unwrap();
    (
        h.count(),
        h.below(),
        h.above(),
        h.counts().to_vec(),
        d,
        h.quantile_bins(0.5),
    )
}

fn quantile_sketch() -> impl Debug {
    let (mut p, mut n) = (vec![0u64; 4096], vec![0u64; 4096]);
    let mut s = QuantileSketch::new(0.01, 1.0e-6, &mut p[..], &mut n[..]).unwrap();
    s.push_slice(&[0.3, 1.7, -2.9, 2.2]).unwrap();
    (
        s.count(),
        s.relative_error(),
        s.covered_range(),
        s.outside_count(),
        s.quantile(0.5),
    )
}

fn quantile_type_numbers() -> impl Debug {
    (QuantileType::from_number(7), QuantileType::Type9.number())
}

fn first_calls() -> Vec<(&'static str, String)> {
    pins! {
        mean(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6]);
        variance(&[1.3, 2.7, 4.1, 7.9], Bias::Corrected);
        variance(&[1.3, 2.7, 4.1, 7.9], Bias::Biased);
        skewness(&[1.3, 2.7, 4.1, 7.9, 3.3], Bias::Corrected);
        kurtosis(&[1.3, 2.7, 4.1, 7.9, 3.3], Bias::Biased);
        weighted_mean(&[1.3, 2.7, 4.1], &[0.7, 1.9, 3.1]);
        weighted_variance(&[1.3, 2.7, 4.1], &[0.7, 1.9, 3.1]);
        weighted_variance_frequency(&[1.3, 2.7, 4.1], &[0.7, 1.9, 3.1]);
        weighted_variance_reliability(&[1.3, 2.7, 4.1], &[0.7, 1.9, 3.1]);
        with(&[0.0; 4], |out| { out.copy_from_slice(&[7.7, 1.3, 4.1, 2.9]); sort_values(out) });
        median(&mut [7.7, 1.3, 4.1, 2.9]);
        with(&[0.0; 4], |out| rank(&[7.7, 1.3, 4.1, 1.3], TieMethod::Average, &mut [0; 4], out));
        quantile(&mut [7.7, 1.3, 4.1, 2.9], 0.37, QuantileType::Type7);
        quantile(&mut [7.7, 1.3, 4.1, 2.9], 0.37, QuantileType::Type1);
        quantile_sorted(&[1.3, 2.9, 4.1, 7.7], 0.37, QuantileType::Type8);
        iqr(&mut [7.7, 1.3, 4.1, 2.9, 5.5], QuantileType::Type6);
        weighted_quantile(&mut [7.7, 1.3, 4.1], &mut [0.7, 1.9, 3.1], 0.37);
        weighted_quantile_sorted(&[1.3, 4.1, 7.7], &[0.7, 1.9, 3.1], 0.37);
        weighted_median(&mut [7.7, 1.3, 4.1], &mut [0.7, 1.9, 3.1]);
        trimmed_mean(&mut [7.7, 1.3, 4.1, 2.9, 9.9], 0.21);
        winsorized_mean(&mut [7.7, 1.3, 4.1, 2.9, 9.9], 0.21);
        hodges_lehmann(&[7.7, 1.3, 4.1, 2.9], &mut [0.0; 10]);
        hodges_lehmann_shift(&[7.7, 1.3, 4.1], &[2.9, 3.1, 0.7], &mut [0.0; 9]);
        mad(&mut [7.7, 1.3, 4.1, 2.9], &mut [0.0; 4]);
        mad_normal(&mut [7.7, 1.3, 4.1, 2.9], &mut [0.0; 4]);
        sn(&[7.7, 1.3, 4.1, 2.9], &mut [0.0; 8]);
        qn(&[7.7, 1.3, 4.1, 2.9], &mut [0.0; 6]);
        pearson(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]);
        spearman(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], &mut [0.0; 18]);
        kendall_tau_b(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]);
        kendall_tau_b_merge(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], &mut [0.0; 18]);
        pearson_test(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], Alternative::TwoSided);
        spearman_test(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], Alternative::Less, &mut [0.0; 18]);
        linear_fit(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]);
        linear_fit_weighted(&[1.3, 2.7, 4.1], &[1.9, 2.2, 5.3], &[0.7, 1.9, 3.1]);
        linear_fit_origin(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]);
        linear_band(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], 3.1, 0.93);
        fit_work_len(10, 3);
        theil_sen_work_len(10);
        with(&[0.0; 2], |co| poly_fit(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], 1, 3.7, &mut [0.0; 200], co, &mut [0.0; 2]));
        with(&[0.0; 2], |co| multi_fit(&[1.0, 1.3, 1.0, 2.7, 1.0, 4.1, 1.0, 7.9], 2, &[1.9, 2.2, 5.3, 6.1], &mut [0.0; 200], co, &mut [0.0; 2]));
        theil_sen(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], 0.9, &mut [0.0; 60]);
    }
    .to_vec()
}

fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        t_test_one_sample(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], 2.3, 0.93);
        t_test_paired(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], 0.93);
        t_test_one_sample_from_summary(3.7, 1.3, 12, 2.3, 0.93);
        t_test_two_sample(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], Variances::Welch, 0.93);
        t_test_two_sample_from_summary(3.7, 1.3, 12, 4.1, 2.3, 9, Variances::Pooled, 0.93);
        cohen_d(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]);
        hedges_g(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]);
        f_test_variances(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]);
        levene(&[&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]], Centre::Median, &mut [0.0; 12]);
        brown_forsythe(&[&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]], &mut [0.0; 12]);
        bartlett(&[&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]]);
        bartlett_from_summary(&[7, 9], &[1.3, 2.9]);
        anova_one_way(&[&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]]);
        anova_one_way_from_summary(&[7, 9], &[1.3, 2.9], &[0.7, 1.9]);
        kruskal_wallis(&[&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4]], &mut [0.0; 60], &mut [0; 60]);
        mann_whitney(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], Alternative::TwoSided, Method::Asymptotic, true, &mut [0.0; 12]);
        wilcoxon(&[1.3, -2.7, 4.1, 0.9, -3.3, 5.6], ZeroMethod::Wilcox, Alternative::TwoSided, Method::Exact, false, &mut [0.0; 18]);
        ratio_of_means(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], Variances::Welch, 0.93);
        ratio_of_means_from_summary(3.7, 1.3, 12, 4.1, 2.3, 9, Variances::Welch, 0.93);
        ratio_of_means_paired(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], 0.93);
        describe_sample(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], 0.93, &mut [0.0; 60]);
        compare_two_groups(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], 0.93);
        compare_paired(&[1.3, 2.7, 4.1, 7.9, 3.3, 5.6], &[1.9, 2.2, 5.3, 6.1, 3.7, 4.4], 0.93);
        with(&[0.0; 3], |o| p_adjust(&[0.011, 0.031, 0.27], AdjustMethod::Holm, o, &mut [0; 3]));
        with(&[false; 3], |o| reject(&[0.011, 0.031, 0.27], 0.05, AdjustMethod::BenjaminiHochberg, o, &mut [0; 3]));
        with(&[0.0; 3], |o| autocovariance_biased(&[1.3, 2.7, 4.1, 3.3, 5.6, 4.4], 2, o));
        with(&[0.0; 3], |o| autocovariance_unbiased(&[1.3, 2.7, 4.1, 3.3, 5.6, 4.4], 2, o));
        with(&[0.0; 3], |o| autocorrelation_biased(&[1.3, 2.7, 4.1, 3.3, 5.6, 4.4], 2, o));
        with(&[0.0; 3], |o| autocorrelation_unbiased(&[1.3, 2.7, 4.1, 3.3, 5.6, 4.4], 2, o));
        ljung_box(&[1.3, 2.7, 4.1, 3.3, 5.6, 4.4], 2);
        with(&[Ok(0.0), Ok(0.0)], |o| mean_batch(&[1.3, 2.7, 4.1, 3.3], 2, o));
        with(&[Ok(0.0), Ok(0.0)], |o| weighted_mean_batch(&[1.3, 2.7, 4.1, 3.3], &[0.7, 1.9, 3.1, 0.4], 2, o));
        with(&[Ok(0.0), Ok(0.0)], |o| pearson_batch(&[1.3, 2.7, 4.1, 3.3], &[2.1, 1.7, 4.9, 5.3], 2, o));
    }
    .to_vec()
}

fn more_calls() -> Vec<(&'static str, String)> {
    pins! {
        chi_square_independence::<f64>(&[12, 7, 9, 15], 2, 2, true);
        with(&[0.0; 4], |o| expected_counts(&[12, 7, 9, 15], 2, 2, o));
        chi_square_gof(&[12, 7, 9], &[9.7, 8.4, 9.9_f64], 0);
        chi_square_gof_uniform::<f64>(&[12, 7, 9]);
        g_test_gof(&[12, 7, 9], &[9.7, 8.4, 9.9_f64], 0);
        g_test_independence::<f64>(&[12, 7, 9, 15], 2, 2);
        cramers_v::<f64>(&[12, 7, 9, 15], 2, 2);
        phi_coefficient::<f64>(12, 7, 9, 15);
        mcnemar::<f64>(7, 13, true);
        fisher_exact::<f64>([[7, 2], [3, 9]], Alternative::TwoSided);
        fisher_conditional_odds_ratio::<f64>([[7, 2], [3, 9]]);
        fisher_odds_ratio_interval::<f64>([[7, 2], [3, 9]], 0.93, Alternative::TwoSided);
        kolmogorov_sf(0.83_f64);
        kuiper_sf(0.83_f64);
        ks_one_sample_work_len(7);
        ks_one_sample(&mut [0.13, 0.41, 0.77], Method::Asymptotic, &mut [0.0; 20]);
        kolmogorov_exact_sf(5, 0.37_f64, &mut [0.0; 400]);
        ks_two_sample(&[1.3, 2.7, 4.1], &[1.9, 3.3, 5.6], Method::Exact, &mut [0.0; 400]);
        kuiper_one_sample(&mut [0.13, 0.41, 0.77]);
        kuiper_two_sample(&[1.3, 2.7, 4.1], &[1.9, 3.3, 5.6], &mut [0.0; 400]);
        anderson_darling_sf(0.83_f64, 1);
        anderson_darling_sf_at(0.83_f64, 2, 0.37);
        anderson_darling_one_sample(&mut [0.13, 0.41, 0.77]);
        anderson_darling_k_sample(&[1.3, 2.7, 4.1, 1.9, 3.3, 5.6], &[3, 3], &mut [0.0; 40]);
        kaplan_meier_at(2.3, &[1.3, 3.1], &[0.37, 0.91], 0.0);
        kaplan_meier_quantile(0.5, &[1.3, 3.1], &[0.37, 0.91], 0.0);
        kaplan_meier_interval(0.37, 0.013, Censoring::Right, 0.93);
        with(&[0.0; 4], |v| kaplan_meier(&[1.3, 3.1, 4.7, 6.1], &[true, false, true, true], Censoring::Right, &mut [0; 4], v, &mut [0.0; 4], &mut [0.0; 4]));
        kaplan_meier_mean(&[1.3, 3.1, 4.7, 6.1], &[true, false, true, true], Censoring::Right, &mut [0; 4]);
        logrank_test(&[1.3, 3.1, 4.7], &[true, false, true], &[2.1, 5.3, 6.1], &[true, true, false], Censoring::Right, CensoredWeight::Logrank, Alternative::TwoSided, &mut [0; 6]);
        generalized_kendall(&[1.3, 3.1, 4.7], &[true, false, true], Censoring::Right, &[2.1, 5.3, 6.1], &[true, true, false], Censoring::Right, Alternative::TwoSided);
        with(&[0usize; 3], |c| histogram_counts(&[0.3, 1.7, 2.9, 2.2], &[0.0, 1.0, 2.0, 3.0], c));
        with(&[0.0; 3], |d| histogram_density(&[0.3, 1.7, 2.9, 2.2], &[0.0, 1.0, 2.0, 3.0], &mut [0; 3], d));
        with(&[0usize; 3], |c| histogram_equal_counts(&[0.3, 1.7, 2.9, 2.2], 0.0, 3.0, 3, c));
        with(&[0.0; 3], |d| histogram_equal_density(&[0.3, 1.7, 2.9, 2.2], 0.0, 3.0, 3, &mut [0; 3], d));
        with(&[0.0; 3], |s| histogram_weighted(&[0.3, 1.7, 2.9, 2.2], &[0.7, 1.9, 3.1, 0.4], &[0.0, 1.0, 2.0, 3.0], s));
        with(&[0.0; 3], |d| histogram_weighted_density(&[0.3, 1.7, 2.9, 2.2], &[0.7, 1.9, 3.1, 0.4], &[0.0, 1.0, 2.0, 3.0], d));
        bin_width_sturges(&[1.3, 2.7, 4.1, 7.9, 3.3]);
        bin_width_scott(&[1.3, 2.7, 4.1, 7.9, 3.3]);
        bin_width_freedman_diaconis(&mut [1.3, 2.7, 4.1, 7.9, 3.3]);
        bandwidth_scott(&[1.3, 2.7, 4.1, 7.9, 3.3]);
        bandwidth_silverman(&[1.3, 2.7, 4.1, 7.9, 3.3]);
        kde_gaussian(&[1.3, 2.7, 4.1], 0.57, 2.3);
        kde_gaussian_cdf(&[1.3, 2.7, 4.1], 0.57, 2.3);
        running_moments();
        running_weighted();
        running_covariance();
        exponential_moments();
        running_histogram();
        quantile_sketch();
        quantile_type_numbers();
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [first_calls(), other_calls(), more_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
