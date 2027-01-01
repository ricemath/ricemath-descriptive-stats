//! SVERIF: fresh oracle points and the dod.md statements, one test or more per statement.
//!
//! `tests/sverif/generated/fresh_points.tsv` is written by `tools/sverif/fresh_points.py`
//! (route O and the C9 scale of `tools/oracle/`); no value here is typed by hand. A row is
//! checked as `|y - o| <= k eps scale` with the `k` and `scale` of the row. The f32 check is
//! the route P statement D4.20: the f32 call on the rounded inputs against the f64 call on
//! the same rounded inputs. The property tests use the fresh samples of the file.

use std::fs;
use std::path::PathBuf;

use ricemath_descriptive_stats::correlation::{kendall_tau_b_merge, pearson_test, spearman_test};
use ricemath_descriptive_stats::fisher::{
    fisher_conditional_odds_ratio, fisher_odds_ratio_interval,
};
use ricemath_descriptive_stats::location::hodges_lehmann_shift;
use ricemath_descriptive_stats::moments::{
    weighted_variance_frequency, weighted_variance_reliability,
};
use ricemath_descriptive_stats::quantile::{
    weighted_median, weighted_quantile, weighted_quantile_sorted,
};
use ricemath_descriptive_stats::{
    Alternative, Bias, Error, Float, MAD_NORMAL, Method, QN_NORMAL, QuantileType, SN_NORMAL,
    TestResult, TieMethod, ZeroMethod, fisher_exact, hodges_lehmann, iqr, kendall_tau_b, kurtosis,
    mad, mad_normal, mann_whitney, mean, median, pearson, qn, quantile, quantile_sorted, rank,
    skewness, sn, sort_values, spearman, trimmed_mean, variance, weighted_mean, weighted_variance,
    wilcoxon, winsorized_mean,
};

/// One row of the fresh points file.
#[derive(Clone)]
struct Fresh {
    function: String,
    x: Vec<f64>,
    y: Vec<f64>,
    a: Vec<f64>,
    field: String,
    oracle: f64,
    scale: f64,
    k: f64,
    /// The route X value (numpy or scipy in float64), if the function has one.
    upstream: Option<f64>,
}

fn list(field: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(',')
        .map(|v| v.parse().expect("a number"))
        .collect()
}

fn fresh() -> Vec<Fresh> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sverif/generated/fresh_points.tsv");
    let text = fs::read_to_string(path).expect("run tools/sverif/fresh_points.py");
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Fresh {
                function: c[0].to_string(),
                x: list(c[1]),
                y: list(c[2]),
                a: list(c[3]),
                field: c[4].to_string(),
                oracle: c[5].parse().expect("an oracle value"),
                scale: c[6].parse().expect("a scale"),
                k: c[7].parse().expect("a k"),
                upstream: (c[8] != "-").then(|| c[8].parse().expect("an upstream value")),
            }
        })
        .collect()
}

fn rows_of(name: &str) -> Vec<Fresh> {
    fresh().into_iter().filter(|r| r.function == name).collect()
}

fn code(v: f64) -> u32 {
    let mut c = 0;
    while f64::from(c) < v {
        c += 1;
    }
    c
}

fn alt(v: f64) -> Alternative {
    match code(v) {
        0 => Alternative::TwoSided,
        1 => Alternative::Less,
        _ => Alternative::Greater,
    }
}

fn tie(v: f64) -> TieMethod {
    match code(v) {
        0 => TieMethod::Average,
        1 => TieMethod::Min,
        2 => TieMethod::Max,
        3 => TieMethod::Dense,
        _ => TieMethod::Ordinal,
    }
}

fn zero(v: f64) -> ZeroMethod {
    match code(v) {
        0 => ZeroMethod::Wilcox,
        1 => ZeroMethod::Pratt,
        _ => ZeroMethod::Zsplit,
    }
}

fn method(v: f64) -> Method {
    if code(v) == 0 {
        Method::Exact
    } else {
        Method::Asymptotic
    }
}

fn bias(v: f64) -> Bias {
    if code(v) == 0 {
        Bias::Biased
    } else {
        Bias::Corrected
    }
}

fn kind(v: f64) -> QuantileType {
    QuantileType::from_number(code(v)).expect("1..=9")
}

fn table(a: &[f64]) -> [[u64; 2]; 2] {
    let c = |i: usize| u64::from(code(a[i]));
    [[c(0), c(1)], [c(2), c(3)]]
}

fn index(field: &str) -> usize {
    field.parse().expect("an index")
}

fn pick<T>(t: TestResult<T>, field: &str) -> T {
    if field == "statistic" {
        t.statistic
    } else {
        t.p_value
    }
}

/// Calls the function of the row with the number type `T` and returns the field of the row.
fn call<T: Float>(r: &Fresh) -> Result<T, Error> {
    let mut x: Vec<T> = r.x.iter().map(|&v| T::from_f64(v)).collect();
    let mut y: Vec<T> = r.y.iter().map(|&v| T::from_f64(v)).collect();
    let a = &r.a;
    let n = x.len() + y.len();
    let mut s = vec![T::ZERO; n * n + 4 * n + 8];
    let ta = |i: usize| T::from_f64(a[i]);
    match r.function.as_str() {
        "sort_values" => sort_values(&mut x).map(|()| x[index(&r.field)]),
        "median" => median(&mut x),
        "rank" => {
            let mut order = vec![0usize; x.len()];
            let mut out = vec![T::ZERO; x.len()];
            rank(&x, tie(a[0]), &mut order, &mut out).map(|()| out[index(&r.field)])
        }
        "quantile" => quantile(&mut x, ta(0), kind(a[1])),
        "quantile_sorted" => quantile_sorted(&x, ta(0), kind(a[1])),
        "iqr" => iqr(&mut x, kind(a[0])),
        "mean" => mean(&x),
        "variance" => variance(&x, bias(a[0])),
        "skewness" => skewness(&x, bias(a[0])),
        "kurtosis" => kurtosis(&x, bias(a[0])),
        "weighted_mean" => weighted_mean(&x, &y),
        "weighted_variance" => weighted_variance(&x, &y),
        "weighted_variance_frequency" => weighted_variance_frequency(&x, &y),
        "weighted_variance_reliability" => weighted_variance_reliability(&x, &y),
        "weighted_quantile" => weighted_quantile(&mut x, &mut y, ta(0)),
        "weighted_quantile_sorted" => weighted_quantile_sorted(&x, &y, ta(0)),
        "weighted_median" => weighted_median(&mut x, &mut y),
        "trimmed_mean" => trimmed_mean(&mut x, ta(0)),
        "winsorized_mean" => winsorized_mean(&mut x, ta(0)),
        "hodges_lehmann" => hodges_lehmann(&x, &mut s),
        "hodges_lehmann_shift" => hodges_lehmann_shift(&x, &y, &mut s),
        "mad" => mad(&mut x, &mut s),
        "mad_normal" => mad_normal(&mut x, &mut s),
        "sn" => sn(&x, &mut s),
        "qn" => qn(&x, &mut s),
        "pearson" => pearson(&x, &y),
        "spearman" => spearman(&x, &y, &mut s),
        "kendall_tau_b" => kendall_tau_b(&x, &y),
        "kendall_tau_b_merge" => kendall_tau_b_merge(&x, &y, &mut s),
        "pearson_test" => pearson_test(&x, &y, alt(a[0])).map(|t| pick(t, &r.field)),
        "spearman_test" => spearman_test(&x, &y, alt(a[0]), &mut s).map(|t| pick(t, &r.field)),
        "mann_whitney" => mann_whitney(&x, &y, alt(a[0]), method(a[1]), a[2] > 0.5, &mut s)
            .map(|t| pick(t, &r.field)),
        "wilcoxon" => wilcoxon(&x, zero(a[0]), alt(a[1]), method(a[2]), a[3] > 0.5, &mut s)
            .map(|t| pick(t, &r.field)),
        "fisher_exact" => fisher_exact(table(a), alt(a[4])).map(|t| pick(t, &r.field)),
        "fisher_conditional_odds_ratio" => fisher_conditional_odds_ratio(table(a)),
        "fisher_odds_ratio_interval" => fisher_odds_ratio_interval(table(a), ta(4), alt(a[5]))
            .map(|(lo, hi)| if r.field == "lo" { lo } else { hi }),
        "MAD_NORMAL" => Ok(T::from_f64(MAD_NORMAL)),
        "SN_NORMAL" => Ok(T::from_f64(SN_NORMAL)),
        "QN_NORMAL" => Ok(T::from_f64(QN_NORMAL)),
        other => panic!("no call for {other}"),
    }
}

fn near(got: f64, want: f64, bound: f64) -> bool {
    got.to_bits() == want.to_bits() || (got - want).abs() <= bound
}

/// The 36 functions of D1.1 and D1.6.
const FUNCTIONS: [&str; 36] = [
    "sort_values",
    "median",
    "rank",
    "quantile",
    "quantile_sorted",
    "iqr",
    "mean",
    "variance",
    "skewness",
    "kurtosis",
    "weighted_mean",
    "weighted_variance",
    "weighted_variance_frequency",
    "weighted_variance_reliability",
    "weighted_quantile",
    "weighted_quantile_sorted",
    "weighted_median",
    "trimmed_mean",
    "winsorized_mean",
    "hodges_lehmann",
    "hodges_lehmann_shift",
    "mad",
    "mad_normal",
    "sn",
    "qn",
    "pearson",
    "spearman",
    "kendall_tau_b",
    "kendall_tau_b_merge",
    "pearson_test",
    "spearman_test",
    "mann_whitney",
    "wilcoxon",
    "fisher_exact",
    "fisher_conditional_odds_ratio",
    "fisher_odds_ratio_interval",
];

/// The fresh file has rows for each of the 36 functions.
#[test]
fn fresh_file_covers_the_36_functions() {
    let rows = fresh();
    for f in FUNCTIONS {
        assert!(rows.iter().any(|r| r.function == f), "no fresh row for {f}");
    }
}

/// D5.15: each binding comparison needs ten distinct fresh inputs per function.
#[test]
fn fresh_binding_inputs_cover_ten_per_function() {
    let rows = fresh();
    let mut short = Vec::new();
    for name in FUNCTIONS {
        let inputs: std::collections::BTreeSet<_> = rows
            .iter()
            .filter(|r| r.function == name)
            .map(|r| format!("{:?}|{:?}|{:?}", r.x, r.y, r.a))
            .collect();
        if inputs.len() < 10 {
            short.push(format!("{name}: {} inputs", inputs.len()));
        }
    }
    assert!(short.is_empty(), "F8 (D5.15): {}", short.join(", "));
}

/// D2.1 to D2.18, D2.20 to D2.22 (route O part), D2.11 (constants): every fresh row in f64.
#[test]
fn fresh_points_f64_route_o() {
    let rows = fresh();
    assert!(rows.len() >= 300, "too few fresh rows: {}", rows.len());
    let mut bad = Vec::new();
    for r in &rows {
        let got = call::<f64>(r);
        let ok = matches!(got, Ok(v) if near(v, r.oracle, r.k * f64::EPSILON * r.scale));
        if !ok {
            bad.push(format!(
                "{} {:?} {:?} {:?} {}: got {got:?}, oracle {:e}",
                r.function, r.x, r.y, r.a, r.field, r.oracle
            ));
        }
    }
    assert!(bad.is_empty(), "failed rows:\n{}", bad.join("\n"));
}

/// The functions with a route X call named in PROVENANCE.md (numpy or scipy).
const ROUTE_X: [&str; 23] = [
    "sort_values",
    "median",
    "rank",
    "quantile",
    "quantile_sorted",
    "iqr",
    "mean",
    "variance",
    "skewness",
    "kurtosis",
    "weighted_mean",
    "weighted_variance",
    "trimmed_mean",
    "winsorized_mean",
    "hodges_lehmann",
    "mad",
    "mad_normal",
    "pearson",
    "spearman",
    "kendall_tau_b",
    "mann_whitney",
    "wilcoxon",
    "fisher_exact",
];

/// F4: the header names the numpy and scipy versions and each route X function has upstream values.
#[test]
fn fresh_header_and_upstream_column() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/sverif/generated/fresh_points.tsv");
    let text = fs::read_to_string(path).expect("run tools/sverif/fresh_points.py");
    let head = text.lines().next().expect("a header");
    for name in ["mpmath ", "numpy ", "scipy ", "upstream route X"] {
        assert!(head.contains(name), "header does not name {name:?}: {head}");
    }
    let rows = fresh();
    for f in ROUTE_X {
        assert!(
            rows.iter().any(|r| r.function == f && r.upstream.is_some()),
            "no upstream value for {f}"
        );
    }
    for r in rows.iter().filter(|r| r.upstream.is_some()) {
        assert!(
            ROUTE_X.contains(&r.function.as_str()),
            "upstream for {}",
            r.function
        );
    }
}

/// D2.1 to D2.18, D2.20 to D2.22 (route X part): each upstream value agrees with the crate within
/// the route X bound of tests/common/mod.rs, `|y - x| <= k * eps * scale + |x - o|`.
#[test]
fn fresh_points_f64_route_x() {
    let rows = fresh();
    let mut bad = Vec::new();
    let mut checked = 0_usize;
    for r in &rows {
        let Some(x) = r.upstream else { continue };
        checked += 1;
        let bound = r.k * f64::EPSILON * r.scale + (x - r.oracle).abs();
        let got = call::<f64>(r);
        if !matches!(got, Ok(v) if near(v, x, bound)) {
            bad.push(format!(
                "{} {:?} {:?} {:?} {}: got {got:?}, upstream {x:e}, oracle {:e}",
                r.function, r.x, r.y, r.a, r.field, r.oracle
            ));
        }
    }
    assert!(checked >= 250, "too few upstream rows: {checked}");
    assert!(bad.is_empty(), "failed rows:\n{}", bad.join("\n"));
}

/// D1.4: every function runs with f32 and f64 at its fresh rows and gives a value.
#[test]
fn every_function_runs_in_f32_and_f64() {
    for r in fresh() {
        assert!(call::<f64>(&r).is_ok(), "f64 {}", r.function);
        // The exact tests refuse an f32 size above the count limit of D3.11 and D3.12.
        let limit = matches!(r.function.as_str(), "mann_whitney" | "wilcoxon")
            && invalid(&call::<f32>(&r), "method");
        assert!(
            call::<f32>(&r).is_ok() || limit,
            "f32 {} {:?}",
            r.function,
            r.x
        );
    }
}

/// D2.23 and D4.20: f32 on rounded inputs against f64 on the same rounded inputs, for the
/// functions whose result is a smooth or an order-statistic function of the data.
#[test]
fn fresh_points_f32_against_f64() {
    let smooth = [
        "mean",
        "variance",
        "median",
        "quantile",
        "mad",
        "hodges_lehmann",
        "pearson",
        "spearman",
        "kendall_tau_b",
    ];
    let mut bad = Vec::new();
    for r in fresh()
        .into_iter()
        .filter(|r| smooth.contains(&r.function.as_str()))
    {
        let round = |v: &Vec<f64>| {
            v.iter()
                .map(|&a| <f32 as Float>::from_f64(a).to_f64())
                .collect::<Vec<f64>>()
        };
        let mut rr = r.clone();
        rr.x = round(&r.x);
        rr.y = round(&r.y);
        let (a, b) = (call::<f32>(&rr), call::<f64>(&rr));
        let bound = r.k * f64::from(f32::EPSILON) * r.scale;
        let ok = matches!((a, b), (Ok(a), Ok(b)) if (f64::from(a) - b).abs() <= bound);
        if !ok {
            bad.push(format!("{} {:?}: f32 {a:?}, f64 {b:?}", rr.function, rr.x));
        }
    }
    assert!(bad.is_empty(), "failed rows:\n{}", bad.join("\n"));
}

/// The fresh one-sample data sets (the x of the median rows).
fn samples() -> Vec<Vec<f64>> {
    rows_of("median").into_iter().map(|r| r.x).collect()
}

fn big(x: &[f64]) -> f64 {
    x.iter().fold(1.0_f64, |m, v| m.max(v.abs()))
}

fn kinds() -> impl Iterator<Item = QuantileType> {
    (1..=9).map(|k| QuantileType::from_number(k).expect("1..=9"))
}

/// D2.5: iqr(kind) = quantile(0.75, kind) - quantile(0.25, kind) for the nine types.
#[test]
fn iqr_is_the_quartile_difference() {
    for x in samples() {
        for k in kinds() {
            let i = iqr(&mut x.clone(), k).expect("iqr");
            let q3 = quantile(&mut x.clone(), 0.75, k).expect("q3");
            let q1 = quantile(&mut x.clone(), 0.25, k).expect("q1");
            assert!(
                (i - (q3 - q1)).abs() <= 32.0 * f64::EPSILON * big(&x),
                "{k:?}"
            );
        }
    }
}

fn invalid<T>(r: &Result<T, Error>, want: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want)
}

fn no_value<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

/// A call with a scratch slice.
type Scratch<'a> = &'a dyn Fn(&mut [f64]) -> Result<f64, Error>;

/// A one-sample function with a scratch slice.
type Two = fn(&[f64], &mut [f64]) -> f64;

/// D3.1: the length ends: empty data and a scratch one too short against long enough.
#[test]
fn range_ends() {
    let x: Vec<f64> = samples()[1].clone();
    let n = x.len();
    let e: [f64; 0] = [];
    let mut s0: [f64; 0] = [];
    assert!(invalid(&mean(&e), "data"));
    assert!(invalid(&median::<f64>(&mut []), "data"));
    assert!(sort_values::<f64>(&mut []).is_ok());
    assert!(invalid(&variance(&[1.0], Bias::Corrected), "data"));
    assert!(invalid(&sn(&[1.0], &mut [0.0; 8]), "data"));
    assert!(invalid(&pearson(&[1.0], &[1.0]), "x"));
    assert!(invalid(&pearson(&x, &x[1..]), "y"));
    let need = |f: Scratch<'_>| -> usize {
        (0..=4 * n * n)
            .find(|&m| f(&mut vec![0.0; m]).is_ok())
            .expect("a length works")
    };
    let calls: [(&str, Scratch<'_>); 7] = [
        ("mad", &|s| mad(&mut x.clone(), s)),
        ("hodges_lehmann", &|s| hodges_lehmann(&x, s)),
        ("sn", &|s| sn(&x, s)),
        ("qn", &|s| qn(&x, s)),
        ("spearman", &|s| spearman(&x, &x, s)),
        ("kendall_tau_b_merge", &|s| kendall_tau_b_merge(&x, &x, s)),
        ("hodges_lehmann_shift", &|s| hodges_lehmann_shift(&x, &x, s)),
    ];
    for (name, f) in calls {
        let m = need(f);
        assert!(m > 0, "{name} needs scratch");
        assert!(
            invalid(&f(&mut vec![0.0; m - 1]), "scratch"),
            "{name} at {}",
            m - 1
        );
    }
    assert!(invalid(&hodges_lehmann(&x, &mut s0), "scratch"));
}

/// D3.2 and D3.18: NaN, +inf and -inf in each data slice give `InvalidInput` with its name.
#[test]
fn non_finite_inputs_name_the_slice() {
    let mut bad = Vec::new();
    for f in FUNCTIONS {
        let Some(r) = fresh().into_iter().find(|r| r.function == f) else {
            continue;
        };
        for (slot, name) in [(0, "x"), (1, "y")] {
            let len = if slot == 0 { r.x.len() } else { r.y.len() };
            if len == 0 {
                continue;
            }
            let want = match (f, slot) {
                (
                    "pearson"
                    | "spearman"
                    | "kendall_tau_b"
                    | "kendall_tau_b_merge"
                    | "pearson_test"
                    | "spearman_test"
                    | "mann_whitney"
                    | "hodges_lehmann_shift",
                    _,
                ) => name,
                (_, 0) => "data",
                _ => "weights",
            };
            for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut rr = r.clone();
                if slot == 0 {
                    rr.x[len - 1] = v;
                } else {
                    rr.y[len - 1] = v;
                }
                let got = call::<f64>(&rr);
                if !invalid(&got, want) {
                    bad.push(format!("{f} {want} {v}: {:?}", call::<f64>(&rr)));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// D3.4: large values do not overflow to inf or NaN.
#[test]
fn large_values() {
    let m = mean(&[f64::MAX, f64::MAX]);
    assert!(matches!(m, Ok(v) if v.to_bits() == f64::MAX.to_bits()) || no_value(&m));
    let q = f64::MAX / 4.0;
    for x in samples() {
        let d: Vec<f64> = x.iter().map(|v| v / 50.0 * q).collect();
        for b in [Bias::Biased, Bias::Corrected] {
            for r in [variance(&d, b), skewness(&d, b)] {
                assert!(matches!(r, Ok(v) if v.is_finite()) || no_value(&r));
            }
        }
        if d.len() >= 4 {
            let k = kurtosis(&d, Bias::Biased);
            assert!(matches!(k, Ok(v) if v.is_finite()) || no_value(&k));
        }
        let mean_d = mean(&d).expect("mean");
        assert!(mean_d.is_finite());
    }
}

/// D3.5: an f32 result above the f32 range is `NoValue`; f64 gives a finite value.
#[test]
fn f32_overflow_is_no_value() {
    let d32 = [3e38_f32, -3e38_f32];
    assert!(no_value(&variance(&d32, Bias::Biased)));
    let d64 = [f64::from(d32[0]), f64::from(d32[1])];
    assert!(variance(&d64, Bias::Biased).expect("f64").is_finite());
}

/// D3.6: p and proportion ends.
#[test]
fn probability_ends() {
    let x = samples()[2].clone();
    for k in kinds() {
        assert!(quantile(&mut x.clone(), 0.0, k).is_ok());
        assert!(quantile(&mut x.clone(), 1.0, k).is_ok());
        for p in [-1e-300, 1.0 + f64::EPSILON, f64::NAN, f64::INFINITY] {
            assert!(invalid(&quantile(&mut x.clone(), p, k), "p"), "{p}");
        }
    }
    for p in [-1e-300, 0.5, f64::NAN, f64::INFINITY] {
        assert!(
            invalid(&trimmed_mean(&mut x.clone(), p), "proportion"),
            "{p}"
        );
        assert!(
            invalid(&winsorized_mean(&mut x.clone(), p), "proportion"),
            "{p}"
        );
    }
}

/// D3.7: type 1 at n p an exact integer is the order statistic x(n p).
#[test]
fn type_1_at_jump_points() {
    let mut x = rows_of("sort_values")
        .into_iter()
        .find(|r| r.x.len() == 8)
        .expect("n = 8")
        .x;
    x.sort_by(f64::total_cmp);
    let t1 = QuantileType::from_number(1).expect("type 1");
    assert_eq!(
        quantile(&mut x.clone(), 0.5, t1).expect("q").to_bits(),
        x[3].to_bits()
    );
    assert_eq!(
        quantile(&mut x.clone(), 0.25, t1).expect("q").to_bits(),
        x[1].to_bits()
    );
}

/// D3.8: `quantile_sorted` refuses unsorted data; `quantile` sorts the slice in place.
#[test]
fn sorted_input_rules() {
    let mut x = samples()[2].clone();
    x.sort_by(|a, b| b.total_cmp(a));
    let k = QuantileType::from_number(7).expect("type 7");
    assert!(invalid(&quantile_sorted(&x, 0.5, k), "data"));
    quantile(&mut x, 0.5, k).expect("q");
    assert!(x.windows(2).all(|w| w[0] <= w[1]));
}

/// D3.10: one value.
#[test]
fn one_value() {
    let v = samples()[0][0];
    assert_eq!(mean(&[v]).expect("mean").to_bits(), v.to_bits());
    assert!(invalid(&variance(&[v], Bias::Corrected), "data"));
    assert_eq!(variance(&[v], Bias::Biased).expect("biased"), 0.0);
}

fn counting(n: u32) -> Vec<f64> {
    (1..=n).map(f64::from).collect()
}

/// D3.11: Mann-Whitney exact refuses ties and sizes above the count limit.
#[test]
fn mann_whitney_exact_limits() {
    let mut s = vec![0.0; 256];
    let r = mann_whitney(
        &[1.0, 2.0],
        &[2.0, 3.0],
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut s,
    );
    assert!(invalid(&r, "method"));
    let run64 = |m: u32| {
        let x = counting(m);
        let y: Vec<f64> = x.iter().map(|v| v + 0.5).collect();
        mann_whitney(
            &x,
            &y,
            Alternative::Less,
            Method::Exact,
            false,
            &mut vec![0.0; 1024],
        )
    };
    assert!(run64(27).is_ok());
    assert!(invalid(&run64(28), "method"));
    let run32 = |m: u32| {
        let x: Vec<f32> = (1..=m)
            .map(|v| f32::from(u16::try_from(v).expect("small")))
            .collect();
        let y: Vec<f32> = x.iter().map(|v| v + 0.5).collect();
        mann_whitney(
            &x,
            &y,
            Alternative::Less,
            Method::Exact,
            false,
            &mut vec![0.0; 1024],
        )
    };
    assert!(run32(12).is_ok());
    assert!(invalid(&run32(13), "method"));
}

/// D3.12: Wilcoxon exact refuses `r >= MANTISSA_DIGITS`.
#[test]
fn wilcoxon_exact_limits() {
    let w64 = |r: u32| {
        wilcoxon(
            &counting(r),
            ZeroMethod::Wilcox,
            Alternative::Less,
            Method::Exact,
            false,
            &mut vec![0.0; 1024],
        )
    };
    assert!(w64(52).is_ok());
    assert!(invalid(&w64(53), "method"));
    let w32 = |r: u32| {
        let d: Vec<f32> = (1..=r)
            .map(|v| f32::from(u16::try_from(v).expect("small")))
            .collect();
        wilcoxon(
            &d,
            ZeroMethod::Wilcox,
            Alternative::Less,
            Method::Exact,
            false,
            &mut vec![0.0; 1024],
        )
    };
    assert!(w32(23).is_ok());
    assert!(invalid(&w32(24), "method"));
    let ties = wilcoxon(
        &[1.0, 1.0, 2.0],
        ZeroMethod::Wilcox,
        Alternative::Less,
        Method::Exact,
        false,
        &mut [0.0; 64],
    );
    assert!(invalid(&ties, "method"));
}

/// D3.13: zero differences: an error or a p-value in [0, 1], never a panic.
#[test]
fn wilcoxon_zero_rules() {
    for d in [
        vec![0.0; 4],
        vec![0.0, 0.0, 0.0, 1.5],
        vec![0.0, 1.0, -2.0, 3.5, 0.0],
    ] {
        for z in [ZeroMethod::Wilcox, ZeroMethod::Pratt, ZeroMethod::Zsplit] {
            for m in [Method::Exact, Method::Asymptotic] {
                let r = wilcoxon(&d, z, Alternative::TwoSided, m, false, &mut [0.0; 128]);
                assert!(
                    matches!(r, Ok(t) if (0.0..=1.0).contains(&t.p_value)) || r.is_err(),
                    "{d:?} {z:?} {m:?}"
                );
            }
        }
        let all_zero = d.iter().all(|v| *v == 0.0);
        let r = wilcoxon(
            &d,
            ZeroMethod::Wilcox,
            Alternative::TwoSided,
            Method::Asymptotic,
            false,
            &mut [0.0; 128],
        );
        assert!(!all_zero || r.is_err());
    }
}

/// D3.14: Mann-Whitney normal approximation with all values tied gives `NoValue`.
#[test]
fn mann_whitney_all_tied() {
    let r = mann_whitney(
        &[2.0; 3],
        &[2.0; 4],
        Alternative::TwoSided,
        Method::Asymptotic,
        true,
        &mut [0.0; 64],
    );
    assert!(no_value(&r));
}

/// D3.15: Fisher at zero cells, zero margins, total 0 and bad confidence levels.
#[test]
fn fisher_edges() {
    let z = fisher_exact::<f64>([[0, 5], [3, 2]], Alternative::TwoSided).expect("zero cell");
    assert!(z.statistic == 0.0 || z.statistic.is_infinite() || z.statistic.is_nan());
    assert!((0.0..=1.0).contains(&z.p_value));
    let margin = fisher_odds_ratio_interval::<f64>([[0, 0], [3, 2]], 0.95, Alternative::TwoSided);
    assert!(matches!(margin, Ok((lo, hi)) if lo == 0.0 && hi == f64::INFINITY) || margin.is_err());
    let empty = fisher_exact::<f64>([[0, 0], [0, 0]], Alternative::TwoSided);
    assert!(matches!(empty, Ok(t) if (t.p_value - 1.0).abs() <= 1e-12) || empty.is_err());
    assert!(invalid(
        &fisher_exact::<f64>([[u64::MAX, 1], [1, 1]], Alternative::TwoSided),
        "table"
    ));
    for c in [0.0, 1.0, f64::NAN] {
        let r = fisher_odds_ratio_interval::<f64>([[3, 4], [5, 6]], c, Alternative::TwoSided);
        assert!(matches!(r, Err(Error::InvalidInput { .. })), "{c}");
    }
}

/// D3.17: `rank` names a short `order` or `out`.
#[test]
fn rank_short_slices() {
    let x = samples()[1].clone();
    let n = x.len();
    let mut out = vec![0.0; n];
    assert!(invalid(
        &rank(&x, TieMethod::Average, &mut vec![0; n - 1], &mut out),
        "order"
    ));
    assert!(invalid(
        &rank(
            &x,
            TieMethod::Average,
            &mut vec![0; n],
            &mut vec![0.0; n - 1]
        ),
        "out"
    ));
}

type One = fn(&[f64]) -> f64;

fn one_sample_fns() -> Vec<(&'static str, One)> {
    vec![
        ("mean", |x| mean(x).expect("mean")),
        ("variance", |x| {
            variance(x, Bias::Corrected).expect("variance")
        }),
        ("median", |x| median(&mut x.to_vec()).expect("median")),
        ("quantile", |x| {
            quantile(
                &mut x.to_vec(),
                0.3,
                QuantileType::from_number(7).expect("7"),
            )
            .expect("q")
        }),
        ("mad", |x| {
            mad(&mut x.to_vec(), &mut vec![0.0; x.len()]).expect("mad")
        }),
        ("sn", |x| sn(x, &mut vec![0.0; 4 * x.len()]).expect("sn")),
        ("qn", |x| {
            qn(x, &mut vec![0.0; x.len() * x.len()]).expect("qn")
        }),
        ("skewness", |x| skewness(x, Bias::Biased).expect("skewness")),
        ("kurtosis", |x| kurtosis(x, Bias::Biased).expect("kurtosis")),
    ]
}

/// D4.1: permutation invariance.
#[test]
fn permutation_invariance() {
    for x in samples().into_iter().filter(|x| x.len() >= 5) {
        let mut rev = x.clone();
        rev.reverse();
        let mut rot = x.clone();
        rot.rotate_left(2);
        for (name, f) in one_sample_fns() {
            let a = f(&x);
            let tol = 64.0 * f64::EPSILON * big(&x).powi(2).max(a.abs());
            assert!(
                (f(&rev) - a).abs() <= tol && (f(&rot) - a).abs() <= tol,
                "{name}"
            );
        }
    }
}

/// D4.2: shift and scale.
#[test]
fn shift_and_scale() {
    for x in samples().into_iter().filter(|x| x.len() >= 5) {
        for (a, b) in [(2.0, 1.5), (0.5, -3.0), (-3.0, 0.25)] {
            let t: Vec<f64> = x.iter().map(|v| a * v + b).collect();
            let tol = 256.0 * f64::EPSILON * big(&t) * big(&x);
            let mut s = vec![0.0; 64 * x.len() * x.len()];
            let loc: [(&str, Two); 4] = [
                ("mean", |x, _| mean(x).expect("mean")),
                ("median", |x, _| median(&mut x.to_vec()).expect("median")),
                ("trimmed", |x, _| {
                    trimmed_mean(&mut x.to_vec(), 0.2).expect("t")
                }),
                ("hl", |x, s| hodges_lehmann(x, s).expect("hl")),
            ];
            for (name, f) in loc {
                assert!(
                    (f(&t, &mut s) - (a * f(&x, &mut s) + b)).abs() <= tol,
                    "{name}"
                );
            }
            let sc: [(&str, Two); 3] = [
                ("mad", |x, s| mad(&mut x.to_vec(), s).expect("mad")),
                ("sn", |x, s| sn(x, s).expect("sn")),
                ("qn", |x, s| qn(x, s).expect("qn")),
            ];
            for (name, f) in sc {
                assert!(
                    (f(&t, &mut s) - a.abs() * f(&x, &mut s)).abs() <= tol,
                    "{name}"
                );
            }
            let v = variance(&x, Bias::Biased).expect("v");
            let vt = variance(&t, Bias::Biased).expect("v");
            assert!((vt - a * a * v).abs() <= tol * big(&t));
        }
    }
}

/// D4.3 and D4.4: quantiles are monotone in p, with the ends at the extremes; bounds.
#[test]
fn quantile_monotone_and_bounded() {
    for x in samples() {
        let lo = x.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = x.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        for k in kinds() {
            let mut last = f64::NEG_INFINITY;
            for i in 0..=100 {
                let q = quantile(&mut x.clone(), f64::from(i) / 100.0, k).expect("q");
                assert!(q >= last && (lo..=hi).contains(&q), "{k:?} {i}");
                last = q;
            }
            assert_eq!(quantile(&mut x.clone(), 0.0, k).expect("q0"), lo, "{k:?}");
            assert_eq!(quantile(&mut x.clone(), 1.0, k).expect("q1"), hi, "{k:?}");
        }
        for m in [
            mean(&x),
            median(&mut x.clone()),
            trimmed_mean(&mut x.clone(), 0.2),
        ] {
            assert!((lo..=hi).contains(&m.expect("value")));
        }
    }
}

/// D4.5: rank conservation for the five tie methods on fresh data with ties.
#[test]
fn rank_conservation() {
    for r in rows_of("rank").into_iter().filter(|r| r.field == "0") {
        let n = r.x.len();
        let nf = f64::from(u32::try_from(n).expect("small"));
        for t in [
            TieMethod::Average,
            TieMethod::Min,
            TieMethod::Max,
            TieMethod::Dense,
            TieMethod::Ordinal,
        ] {
            let mut out = vec![0.0; n];
            rank(&r.x, t, &mut vec![0; n], &mut out).expect("rank");
            assert!(out.iter().all(|v| (1.0..=nf).contains(v)), "{t:?}");
            if t == TieMethod::Average {
                assert_eq!(out.iter().sum::<f64>(), nf * (nf + 1.0) / 2.0);
            }
            if t == TieMethod::Ordinal {
                let mut s = out.clone();
                s.sort_by(f64::total_cmp);
                assert_eq!(
                    s,
                    (1..=n)
                        .map(|i| f64::from(u32::try_from(i).expect("small")))
                        .collect::<Vec<_>>()
                );
            }
        }
    }
}

fn mw(x: &[f64], y: &[f64], a: Alternative) -> TestResult<f64> {
    mann_whitney(x, y, a, Method::Exact, false, &mut vec![0.0; 1024]).expect("mw")
}

/// D4.6 and D4.8: Mann-Whitney swaps, and the exact p-values close.
#[test]
fn mann_whitney_swaps() {
    for r in rows_of("mann_whitney")
        .into_iter()
        .filter(|r| r.a[1] < 0.5 && r.field == "p_value")
    {
        let (x, y) = (&r.x, &r.y);
        let mn = f64::from(u32::try_from(x.len() * y.len()).expect("small"));
        let u = mw(x, y, Alternative::TwoSided);
        let v = mw(y, x, Alternative::TwoSided);
        assert_eq!(u.statistic + v.statistic, mn);
        assert!((u.p_value - v.p_value).abs() <= 16.0 * f64::EPSILON);
        let (l, g) = (mw(x, y, Alternative::Less), mw(x, y, Alternative::Greater));
        let (l2, g2) = (mw(y, x, Alternative::Less), mw(y, x, Alternative::Greater));
        assert!((l.p_value - g2.p_value).abs() <= 16.0 * f64::EPSILON);
        assert!((g.p_value - l2.p_value).abs() <= 16.0 * f64::EPSILON);
        for p in [u.p_value, l.p_value, g.p_value] {
            assert!((0.0..=1.0).contains(&p));
        }
        assert!(l.p_value + g.p_value >= 1.0);
    }
}

/// D4.7 and D4.8: Wilcoxon negation swaps less and greater; T+ + T- = r(r + 1)/2.
#[test]
fn wilcoxon_negation() {
    for d in samples() {
        let neg: Vec<f64> = d.iter().map(|v| -v).collect();
        let w = |d: &[f64], a| {
            wilcoxon(
                d,
                ZeroMethod::Wilcox,
                a,
                Method::Exact,
                false,
                &mut vec![0.0; 1024],
            )
            .expect("w")
        };
        let (l, g) = (w(&d, Alternative::Less), w(&d, Alternative::Greater));
        let (ln, gn) = (w(&neg, Alternative::Less), w(&neg, Alternative::Greater));
        assert!((l.p_value - gn.p_value).abs() <= 16.0 * f64::EPSILON);
        assert!((g.p_value - ln.p_value).abs() <= 16.0 * f64::EPSILON);
        let r = f64::from(u32::try_from(d.len()).expect("small"));
        assert_eq!(l.statistic + ln.statistic, r * (r + 1.0) / 2.0);
        assert!(l.p_value + g.p_value >= 1.0);
        assert!((0.0..=1.0).contains(&w(&d, Alternative::TwoSided).p_value));
    }
}

fn tables() -> Vec<[[u64; 2]; 2]> {
    rows_of("fisher_exact")
        .iter()
        .map(|r| table(&r.a))
        .collect()
}

/// D4.9, D4.10 and D4.8: Fisher symmetries and bounds at the fresh tables.
#[test]
fn fisher_symmetries() {
    let f = |t, a| fisher_exact::<f64>(t, a).expect("fisher");
    for t in tables() {
        let [[a, b], [c, d]] = t;
        let two = f(t, Alternative::TwoSided);
        let tol = 1e-12 * two.p_value.max(1e-300);
        for s in [[[c, d], [a, b]], [[b, a], [d, c]], [[a, c], [b, d]]] {
            assert!((f(s, Alternative::TwoSided).p_value - two.p_value).abs() <= tol);
        }
        let rows = f([[c, d], [a, b]], Alternative::TwoSided);
        assert!((rows.statistic * two.statistic - 1.0).abs() <= 1e-14);
        let tr = [[a, c], [b, d]];
        for alt in [Alternative::Less, Alternative::Greater] {
            let p = f(t, alt).p_value;
            assert!((f(tr, alt).p_value - p).abs() <= 1e-12 * p.max(1e-300));
        }
        let (l, g) = (
            f(t, Alternative::Less).p_value,
            f(t, Alternative::Greater).p_value,
        );
        assert!(two.p_value >= l.min(g) * (1.0 - 1e-12) && two.p_value <= 1.0);
        assert!(l + g >= 1.0 - 1e-12);
        let end = f([[0, b], [c, d]], Alternative::Greater);
        assert!((end.p_value - 1.0).abs() <= 1e-12, "{:?}", end.p_value);
    }
}

/// D4.12: `spearman` is `pearson` of the average ranks; kendall +-1; increasing transforms.
#[test]
fn rank_correlations() {
    for r in rows_of("spearman") {
        let n = r.x.len();
        let rk = |v: &[f64]| {
            let mut out = vec![0.0; n];
            rank(v, TieMethod::Average, &mut vec![0; n], &mut out).expect("rank");
            out
        };
        let mut s = vec![0.0; 8 * n];
        let sp = spearman(&r.x, &r.y, &mut s).expect("spearman");
        assert!((sp - pearson(&rk(&r.x), &rk(&r.y)).expect("p")).abs() <= 64.0 * f64::EPSILON);
        let cube: Vec<f64> = r.x.iter().map(|v| v * v * v).collect();
        let ex: Vec<f64> = r.y.iter().map(|v| v.exp()).collect();
        assert!((spearman(&cube, &ex, &mut s).expect("s") - sp).abs() <= 64.0 * f64::EPSILON);
        let kt = kendall_tau_b(&r.x, &r.y).expect("k");
        assert!((kendall_tau_b(&cube, &ex).expect("k") - kt).abs() <= 16.0 * f64::EPSILON);
        let mut up = r.x.clone();
        up.sort_by(f64::total_cmp);
        let down: Vec<f64> = up.iter().map(|v| -v).collect();
        assert_eq!(kendall_tau_b(&up, &up).expect("k"), 1.0);
        assert_eq!(kendall_tau_b(&up, &down).expect("k"), -1.0);
    }
}

/// D4.13: skewness of a symmetric sample is 0; excess kurtosis of a two-point sample is -2.
#[test]
fn moment_identities() {
    for x in samples() {
        let sym: Vec<f64> = x
            .iter()
            .chain(x.iter().map(|v| -v).collect::<Vec<_>>().iter())
            .copied()
            .collect();
        assert!(skewness(&sym, Bias::Biased).expect("s").abs() <= 1e-12);
        let two = [x[0], x[0], x[1], x[1]];
        if x[0].to_bits() != x[1].to_bits() {
            assert!((kurtosis(&two, Bias::Biased).expect("k") + 2.0).abs() <= 64.0 * f64::EPSILON);
        }
    }
}

/// D4.15: weighted mean and variance under equal, scaled and zero weights.
#[test]
fn weight_properties() {
    for r in rows_of("weighted_mean") {
        let x = &r.x;
        let tol = 64.0 * f64::EPSILON * big(x) * big(x);
        let ones = vec![1.0; x.len()];
        assert!((weighted_mean(x, &ones).expect("wm") - mean(x).expect("m")).abs() <= tol);
        let w3: Vec<f64> = r.y.iter().map(|v| 3.0 * v).collect();
        assert!(
            (weighted_mean(x, &w3).expect("a") - weighted_mean(x, &r.y).expect("b")).abs() <= tol
        );
        assert!(
            (weighted_variance(x, &w3).expect("a") - weighted_variance(x, &r.y).expect("b")).abs()
                <= tol
        );
        let mut w0 = r.y.clone();
        w0[0] = 0.0;
        let rest = weighted_mean(&x[1..], &r.y[1..]).expect("rest");
        assert!((weighted_mean(x, &w0).expect("zero") - rest).abs() <= tol);
    }
}

/// D4.16: limits of p and of the proportion.
#[test]
fn limits() {
    for x in samples().into_iter().filter(|x| x.len() >= 5) {
        let tol = 16.0 * f64::EPSILON * big(&x);
        let m = mean(&x).expect("mean");
        assert!((trimmed_mean(&mut x.clone(), 0.0).expect("t") - m).abs() <= tol);
        assert!((winsorized_mean(&mut x.clone(), 0.0).expect("w") - m).abs() <= tol);
        let med = median(&mut x.clone()).expect("median");
        let near_half = 0.5 - f64::EPSILON;
        assert!((trimmed_mean(&mut x.clone(), near_half).expect("t") - med).abs() <= tol);
        let k = QuantileType::from_number(7).expect("7");
        let lo = x.iter().copied().fold(f64::INFINITY, f64::min);
        assert!((quantile(&mut x.clone(), 1e-300, k).expect("q") - lo).abs() <= tol);
    }
}

/// D4.17: mad with a majority of equal values is 0; `mad_normal / mad = MAD_NORMAL`.
#[test]
fn mad_identities() {
    for x in samples() {
        let n = x.len();
        let mut s = vec![0.0; 4 * n * n + 8];
        let mut half = x.clone();
        for v in half.iter_mut().take(n / 2 + 1) {
            *v = x[0];
        }
        assert_eq!(mad(&mut half, &mut s).expect("mad"), 0.0);
        let a = mad(&mut x.clone(), &mut s).expect("mad");
        let b = mad_normal(&mut x.clone(), &mut s).expect("mad_normal");
        assert!((b - a * MAD_NORMAL).abs() <= 16.0 * f64::EPSILON * b.abs());
        let two = [x[0], x[1]];
        let d = (x[0] - x[1]).abs();
        assert!(
            (sn(&two, &mut s).expect("sn") - d * SN_NORMAL).abs()
                <= 16.0 * f64::EPSILON * d * SN_NORMAL
        );
        assert!(
            (qn(&two, &mut s).expect("qn") - d * QN_NORMAL).abs()
                <= 16.0 * f64::EPSILON * d * QN_NORMAL
        );
    }
}

/// D4.18: sorting is idempotent and keeps the multiset.
#[test]
fn sort_idempotent() {
    for x in samples() {
        let mut a = x.clone();
        sort_values(&mut a).expect("sort");
        let once = a.clone();
        sort_values(&mut a).expect("sort");
        assert_eq!(a, once);
        let mut b = x.clone();
        b.sort_by(f64::total_cmp);
        assert_eq!(a, b);
    }
}

/// D4.19: Hodges-Lehmann of a sample symmetric around c is c; the shift of x + c against x is c.
#[test]
fn hodges_lehmann_symmetry() {
    let c = 1.5;
    for x in samples() {
        let n = x.len();
        let mut s = vec![0.0; 8 * n * n + 8];
        let sym: Vec<f64> = x
            .iter()
            .map(|v| c + v)
            .chain(x.iter().map(|v| c - v))
            .collect();
        assert!(
            (hodges_lehmann(&sym, &mut s).expect("hl") - c).abs()
                <= 16.0 * f64::EPSILON * big(&sym)
        );
        let moved: Vec<f64> = x.iter().map(|v| v + c).collect();
        let sh = hodges_lehmann_shift(&moved, &x, &mut s).expect("shift");
        assert!((sh - c).abs() <= 16.0 * f64::EPSILON * big(&moved));
    }
}

/// D2.19: `kendall_tau_b_merge` equals `kendall_tau_b` on every fresh pair.
#[test]
fn kendall_merge_equals_plain_on_fresh_pairs() {
    for r in fresh().iter().filter(|r| r.function == "pearson") {
        let mut scratch = vec![0.0; 4 * r.x.len()];
        let a = kendall_tau_b(&r.x, &r.y).expect("plain");
        let b = kendall_tau_b_merge(&r.x, &r.y, &mut scratch).expect("merge");
        assert!((a - b).abs() <= 16.0 * f64::EPSILON, "{a} {b}");
    }
}

/// D3.3: -0 and +0 are ties in rank.
#[test]
fn signed_zeros_are_ties() {
    let data = [-0.0, 0.0, f64::MIN_POSITIVE, f64::MAX];
    let mut order = [0usize; 4];
    let mut out = [0.0; 4];
    rank(&data, TieMethod::Average, &mut order, &mut out).expect("rank");
    assert_eq!(out[0], out[1]);
}

/// D3.9: a constant input gives `NoValue`.
#[test]
fn constant_input_gives_no_value() {
    let c = [1.0; 4];
    let mut s = [0.0; 16];
    assert!(no_value(&skewness(&c, Bias::Biased)));
    assert!(no_value(&kurtosis(&c, Bias::Biased)));
    assert!(no_value(&pearson(&c, &c)));
    assert!(no_value(&spearman(&c, &c, &mut s)));
    assert!(no_value(&kendall_tau_b(&c, &c)));
}

/// D3.19: Display names the argument.
#[test]
fn display_names_the_argument() {
    let e = mean::<f64>(&[f64::NAN]).expect_err("NaN");
    assert!(e.to_string().contains("data"), "{e}");
}

/// D4.11 and D4.14 on the fresh samples.
#[test]
fn fresh_properties() {
    for r in fresh().iter().filter(|r| r.function == "pearson") {
        let neg: Vec<f64> = r.x.iter().map(|v| -v).collect();
        assert!((pearson(&r.x, &r.x).expect("x x") - 1.0).abs() <= 64.0 * f64::EPSILON);
        assert!((pearson(&r.x, &neg).expect("x -x") + 1.0).abs() <= 64.0 * f64::EPSILON);
        let n = f64::from(u32::try_from(r.x.len()).expect("small n"));
        let b = variance(&r.x, Bias::Biased).expect("biased");
        let c = variance(&r.x, Bias::Corrected).expect("corrected");
        assert!((b * n / (n - 1.0) - c).abs() <= 16.0 * f64::EPSILON * c);
    }
}

/// D4.11 (recheck 2): the three correlations are symmetric in (x, y) and keep their value
/// under the positive affine map v -> 2 v + 3 of either argument, within 64 eps.
#[test]
fn fresh_correlation_symmetry_and_affine_maps() {
    type Corr = fn(&[f64], &[f64]) -> Result<f64, Error>;
    let tol = 64.0 * f64::EPSILON;
    let funcs: [(&str, Corr); 3] = [
        ("pearson", pearson),
        ("spearman", |x, y| {
            spearman(x, y, &mut vec![0.0; 8 * x.len()])
        }),
        ("kendall_tau_b", kendall_tau_b),
    ];
    for (name, f) in funcs {
        let rows = rows_of(name);
        assert!(!rows.is_empty(), "{name}: no fresh rows");
        for r in rows {
            let xy = f(&r.x, &r.y).expect("x y");
            assert!((-1.0..=1.0).contains(&xy), "{name}: {xy} outside [-1, 1]");
            assert!(
                (f(&r.y, &r.x).expect("y x") - xy).abs() <= tol,
                "{name}: symmetry"
            );
            let ax: Vec<f64> = r.x.iter().map(|v| 2.0 * v + 3.0).collect();
            let ay: Vec<f64> = r.y.iter().map(|v| 2.0 * v + 3.0).collect();
            assert!(
                (f(&ax, &r.y).expect("ax y") - xy).abs() <= tol,
                "{name}: map of x"
            );
            assert!(
                (f(&r.x, &ay).expect("x ay") - xy).abs() <= tol,
                "{name}: map of y"
            );
        }
    }
}

/// D4.14 weighted part (recheck 2): equal weights w give the biased variance; integer weights
/// give the variance of the repeated data (biased for `weighted_variance`, corrected for
/// `weighted_variance_frequency`). Bound: 256 eps times (variance + mean^2).
#[test]
fn fresh_weighted_variance_relations() {
    for r in rows_of("variance") {
        let x = &r.x;
        let b = variance(x, Bias::Biased).expect("biased");
        let m = mean(x).expect("mean");
        let tol = 256.0 * f64::EPSILON * (b + m * m);
        for w in [0.5, 1.0, 3.0] {
            let ws = vec![w; x.len()];
            let got = weighted_variance(x, &ws).expect("equal weights");
            assert!((got - b).abs() <= tol, "equal weights {w}: {got} vs {b}");
        }
        let counts: Vec<usize> = (0..x.len()).map(|i| 1 + i % 3).collect();
        let ws: Vec<f64> = counts
            .iter()
            .map(|&c| f64::from(u32::try_from(c).expect("small")))
            .collect();
        let rep: Vec<f64> = x
            .iter()
            .zip(&counts)
            .flat_map(|(&v, &c)| core::iter::repeat_n(v, c))
            .collect();
        let rb = variance(&rep, Bias::Biased).expect("repeated biased");
        let rc = variance(&rep, Bias::Corrected).expect("repeated corrected");
        let wb = weighted_variance(x, &ws).expect("integer weights");
        let wf = weighted_variance_frequency(x, &ws).expect("frequency weights");
        assert!((wb - rb).abs() <= tol, "integer weights: {wb} vs {rb}");
        assert!(
            (wf - rc).abs() <= 2.0 * tol,
            "frequency weights: {wf} vs {rc}"
        );
    }
}

/// Given current open findings, the report ends with their lowest grade and base.
#[test]
fn report_grade_matches_open_findings() {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/sverif");
    // Verification documents are not included in the published crate archive.
    if !folder.is_dir() {
        return;
    }
    let report = fs::read_to_string(folder.join("report.md")).expect("verification report");
    let current = report
        .split("## Current finding grades\n")
        .nth(1)
        .expect("current finding table");
    let mut lowest = 'A';
    let mut findings = 0;
    for line in current.lines().take_while(|line| !line.starts_with("## ")) {
        if !line.starts_with("| F") || line.starts_with("| Finding |") {
            continue;
        }
        let columns: Vec<_> = line.split('|').map(str::trim).collect();
        let grade = columns[3];
        assert!(matches!(grade, "A" | "B" | "C" | "D" | "F"));
        assert!(!columns[4].is_empty(), "finding needs evidence: {line}");
        match columns[2] {
            "open" => lowest = lowest.max(grade.chars().next().expect("grade")),
            "closed" => assert_eq!(grade, "A"),
            other => panic!("unknown finding disposition: {other}"),
        }
        findings += 1;
    }
    assert!(findings >= 8, "findings must be explicitly accounted for");
    let last = report.lines().last().expect("final grade line");
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], lowest.to_string());
    assert_eq!(fields[2], "2027-01-01");
    assert_eq!(fields[3], "4fe38fc82d771f043b69129e000a904763746968");
}
