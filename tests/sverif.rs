//! SVERIF-2: fresh oracle points and the dod.md statements that had no test yet.
//!
//! `tests/sverif/generated/fresh_points.tsv` is written by `tools/sverif/fresh_points.py`
//! (route O, `tools/oracle/formulas.py`); no value here is typed by hand. The f64 bound is
//! the C9 form `k eps scale` (k = 64 for pearson, 16 otherwise; scale = the largest
//! magnitude of the inputs, squared for variance, 1 for the correlations). The f32 check is
//! the route P statement D4.20: the f32 call on the rounded inputs against the f64 call on
//! the same rounded inputs, within 16 f32 eps times the same scale.

use std::fs;
use std::path::PathBuf;

use ricemath_stats::correlation::kendall_tau_b_merge;
use ricemath_stats::{
    Bias, Error, Float, QuantileType, TieMethod, hodges_lehmann, kendall_tau_b, kurtosis, mad,
    mean, median, pearson, quantile, rank, skewness, spearman, variance,
};

/// One row of the fresh points file.
struct Fresh {
    function: String,
    x: Vec<f64>,
    y: Vec<f64>,
    arg: String,
    oracle: f64,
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
                arg: c[3].to_string(),
                oracle: c[4].parse().expect("an oracle value"),
            }
        })
        .collect()
}

/// Calls the function of the row with the number type `T`.
fn call<T: Float>(r: &Fresh) -> Result<T, Error> {
    let x: Vec<T> = r.x.iter().map(|&v| T::from_f64(v)).collect();
    let y: Vec<T> = r.y.iter().map(|&v| T::from_f64(v)).collect();
    let n = x.len();
    let mut scratch = vec![T::ZERO; n * (n + 1) / 2 + 2 * n];
    match r.function.as_str() {
        "mean" => mean(&x),
        "variance" => variance(
            &x,
            if r.arg == "0" {
                Bias::Biased
            } else {
                Bias::Corrected
            },
        ),
        "median" => median(&mut x.clone()),
        "quantile" => {
            let (p, k) = r.arg.split_once('/').expect("p/kind");
            let kind = QuantileType::from_number(k.parse().expect("kind")).expect("1..=9");
            quantile(&mut x.clone(), T::from_f64(p.parse().expect("p")), kind)
        }
        "mad" => mad(&mut x.clone(), &mut scratch),
        "hodges_lehmann" => hodges_lehmann(&x, &mut scratch),
        "pearson" => pearson(&x, &y),
        "spearman" => spearman(&x, &y, &mut scratch),
        "kendall_tau_b" => kendall_tau_b(&x, &y),
        other => panic!("no call for {other}"),
    }
}

fn scale(r: &Fresh) -> (f64, f64) {
    let big = r.x.iter().fold(1.0_f64, |m, v| m.max(v.abs()));
    match r.function.as_str() {
        "pearson" => (64.0, 1.0),
        "spearman" | "kendall_tau_b" => (16.0, 1.0),
        "variance" => (16.0, big * big),
        _ => (16.0, big),
    }
}

/// D2.1, D2.2, D2.3, D2.4, D2.7, D2.9, D2.18 (route O part) at the fresh points, f64.
#[test]
fn fresh_points_f64_route_o() {
    let rows = fresh();
    assert!(rows.len() >= 80, "too few fresh rows: {}", rows.len());
    let mut bad = Vec::new();
    for r in &rows {
        let (k, s) = scale(r);
        let got = call::<f64>(r);
        let ok = matches!(got, Ok(v) if (v - r.oracle).abs() <= k * f64::EPSILON * s);
        if !ok {
            bad.push(format!(
                "{} {:?} {}: got {got:?}, oracle {:e}",
                r.function, r.x, r.arg, r.oracle
            ));
        }
    }
    assert!(bad.is_empty(), "failed rows:\n{}", bad.join("\n"));
}

/// D2.23 and D4.20: f32 on rounded inputs against f64 on the same rounded inputs.
#[test]
fn fresh_points_f32_against_f64() {
    let mut bad = Vec::new();
    for r in fresh() {
        let round = |v: &Vec<f64>| {
            v.iter()
                .map(|&a| <f32 as Float>::from_f64(a).to_f64())
                .collect::<Vec<f64>>()
        };
        let rr = Fresh {
            function: r.function.clone(),
            x: round(&r.x),
            y: round(&r.y),
            arg: r.arg.clone(),
            oracle: r.oracle,
        };
        let (_, s) = scale(&rr);
        let (a, b) = (call::<f32>(&rr), call::<f64>(&rr));
        let ok = matches!((a, b), (Ok(a), Ok(b)) if (f64::from(a) - b).abs() <= 16.0 * f64::from(f32::EPSILON) * s);
        if !ok {
            bad.push(format!(
                "{} {:?} {}: f32 {a:?}, f64 {b:?}",
                rr.function, rr.x, rr.arg
            ));
        }
    }
    assert!(bad.is_empty(), "failed rows:\n{}", bad.join("\n"));
}

/// D2.19: `kendall_tau_b_merge` equals `kendall_tau_b` on every fresh pair.
#[test]
fn kendall_merge_equals_plain_on_fresh_pairs() {
    for r in fresh().iter().filter(|r| !r.y.is_empty()) {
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
    assert!(matches!(
        skewness(&c, Bias::Biased),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        kurtosis(&c, Bias::Biased),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(pearson(&c, &c), Err(Error::NoValue { .. })));
    assert!(matches!(
        spearman(&c, &c, &mut s),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(kendall_tau_b(&c, &c), Err(Error::NoValue { .. })));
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
