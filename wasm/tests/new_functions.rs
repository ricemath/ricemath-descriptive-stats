//! The wasm module gives the values of the oracle rows of tests/data for the histogram, line fit,
//! polynomial fit, multiple fit and Theil-Sen functions. The data files are read in place; the
//! tolerance of each regression value is the one of the row (k eps scale), and each group also
//! gets invalid inputs that must name the field.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test reports a failure by panicking"
)]
use ricemath_descriptive_stats_wasm::{FUNCTION_NAMES, Fault, call};

const NEW: [&str; 13] = [
    "linear_fit",
    "linear_fit_weighted",
    "linear_fit_origin",
    "linear_band",
    "poly_fit",
    "multi_fit",
    "theil_sen",
    "histogram_counts",
    "histogram_density",
    "histogram_equal_counts",
    "histogram_equal_density",
    "histogram_weighted",
    "histogram_weighted_density",
];

fn number(name: &str) -> u32 {
    let at = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(name))
        .expect("function listed");
    u32::try_from(at).expect("small index")
}

fn list(s: &str) -> Vec<f64> {
    if s == "-" {
        return Vec::new();
    }
    s.split(',').map(|v| v.parse().expect("number")).collect()
}

fn rows(file: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(format!("../tests/data/{file}.tsv"))
        .expect("data file")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// Value of `key` in a `key=value;key=value` column.
fn key<'a>(aux: &'a str, name: &str) -> &'a str {
    aux.split(';')
        .find_map(|p| p.strip_prefix(name).and_then(|r| r.strip_prefix('=')))
        .expect("key present")
}

fn with_len(v: &[f64]) -> Vec<f64> {
    #[expect(clippy::cast_precision_loss, reason = "test lengths are tiny")]
    let mut out = vec![v.len() as f64];
    out.extend_from_slice(v);
    out
}

fn run(name: &str, args: &[f64]) -> Result<Vec<f64>, Fault> {
    let mut got = vec![99.0];
    call::<f64>(number(name), args, &mut got).map(|()| got)
}

fn histogram_args(f: &[String]) -> Vec<f64> {
    let data = list(&f[1]);
    let aux = &f[2];
    match f[0].as_str() {
        "histogram_counts" | "histogram_density" => {
            [with_len(&data), list(key(aux, "edges"))].concat()
        }
        "histogram_weighted" | "histogram_weighted_density" => [
            with_len(&data),
            with_len(&list(key(aux, "weights"))),
            list(key(aux, "edges")),
        ]
        .concat(),
        _ => [
            data,
            vec![
                key(aux, "lo").parse().expect("lo"),
                key(aux, "hi").parse().expect("hi"),
                key(aux, "bins").parse().expect("bins"),
            ],
        ]
        .concat(),
    }
}

#[test]
fn histogram_rows_match_the_oracle() {
    let mut seen = [0_usize; 6];
    for f in rows("histogram") {
        let Some(at) = NEW[7..].iter().position(|g| *g == f[0]) else {
            continue;
        };
        let got = run(&f[0], &histogram_args(&f)).expect("valid row");
        let want = list(&f[3]);
        assert_eq!(got.len(), want.len(), "{} length", f[0]);
        for (g, w) in got.iter().zip(&want) {
            assert!(
                (g - w).abs() <= 1e-12 * w.abs().max(1.0),
                "{}: {g} vs {w}",
                f[0]
            );
        }
        seen[at] += 1;
    }
    assert!(
        seen.iter().all(|n| *n > 0),
        "every function has rows: {seen:?}"
    );
}

fn regression_args(f: &[String]) -> Vec<f64> {
    let (x, y, aux) = (list(&f[1]), list(&f[2]), &f[3]);
    match f[0].as_str() {
        "linear_fit" | "linear_fit_origin" => [with_len(&x), y].concat(),
        "linear_fit_weighted" => [with_len(&x), with_len(&y), list(aux)].concat(),
        "linear_band" | "theil_sen" | "poly_fit" => [with_len(&x), y, list(aux)].concat(),
        _ => {
            let (columns, design) = aux.split_once('|').expect("columns|design");
            [with_len(&list(design)), y, list(columns)].concat()
        }
    }
}

#[test]
fn regression_rows_match_the_oracle() {
    let eps = f64::EPSILON;
    let mut seen = [0_usize; 7];
    let mut failures = 0_usize;
    for f in rows("regression") {
        let Some(at) = NEW[..7].iter().position(|g| *g == f[0]) else {
            continue;
        };
        let result = run(&f[0], &regression_args(&f));
        if f[4] != "-" {
            let Err(Fault::Core(e)) = result else {
                panic!("{} must fail with {}", f[0], f[4])
            };
            let text = format!("{e:?}");
            let field = f[4].strip_prefix("InvalidInput:");
            assert!(field.is_none_or(|n| text.contains(n)), "{}: {text}", f[0]);
            failures += 1;
            continue;
        }
        let got = result.expect("valid row");
        let want: Vec<&str> = f[5].split(';').collect();
        assert_eq!(got.len(), want.len(), "{} length", f[0]);
        for (g, w) in got.iter().zip(&want) {
            let p: Vec<&str> = w.split(':').collect();
            let (value, scale, k): (f64, f64, f64) = (
                p[1].parse().expect("value"),
                p[2].parse().expect("scale"),
                p[3].parse().expect("k"),
            );
            assert!(
                (g - value).abs() <= k * eps * scale,
                "{} {}: {g} vs {value}",
                f[0],
                p[0]
            );
        }
        seen[at] += 1;
    }
    assert!(
        seen.iter().all(|n| *n > 0),
        "every function has rows: {seen:?}"
    );
    assert!(failures >= 10, "invalid rows are replayed: {failures}");
}

#[test]
fn invalid_inputs_report_the_field() {
    for (name, args, field) in [
        ("histogram_counts", vec![1.0, f64::NAN, 0.0, 1.0], "data"),
        (
            "histogram_equal_counts",
            vec![1.0, 2.0, 0.0, 1.0, 0.0],
            "bins",
        ),
        (
            "histogram_weighted",
            vec![2.0, 1.0, 2.0, 1.0, -1.0, 0.0, 3.0],
            "weights",
        ),
        ("linear_fit", vec![2.0, 1.0, 1.0, 1.0, 2.0], "x"),
        (
            "linear_band",
            vec![3.0, 1.0, 2.0, 3.0, 1.0, 2.0, 4.0, 2.0, 1.5],
            "level",
        ),
        (
            "poly_fit",
            vec![3.0, 0.0, 1.0, 2.0, 1.0, 2.0, 3.0, 5.0, 0.0],
            "x",
        ),
        (
            "multi_fit",
            vec![2.0, 1.0, 2.0, 1.0, 2.0, 3.0, 4.0, 5.0, 2.0],
            "design",
        ),
        (
            "theil_sen",
            vec![3.0, 0.0, 1.0, 2.0, 1.0, 2.0, 3.0, 1.0],
            "level",
        ),
    ] {
        let mut out = vec![99.0];
        let Err(Fault::Core(e)) = call::<f64>(number(name), &args, &mut out) else {
            panic!("{name} must fail")
        };
        assert!(out.is_empty(), "{name} clears the result");
        let text = format!("{e:?}");
        assert!(text.contains(field), "{name}: {text}");
    }
    let mut out = Vec::new();
    assert!(matches!(
        call::<f64>(number("poly_fit"), &[1.0], &mut out),
        Err(Fault::BadCall(_))
    ));
}
