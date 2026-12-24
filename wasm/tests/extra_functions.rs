//! The wasm module gives the same values as the oracle rows of tests/data for the C functions
//! that were added after the first 36 (bin widths, bandwidths, kernel density, autocorrelation).
//! The data files are read in place; one invalid input is checked for each group.
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "a test reports a failure by panicking"
)]
use ricemath_descriptive_stats_wasm::{Fault, call};

const GROUPS: [&str; 12] = [
    "bin_width_sturges",
    "bin_width_scott",
    "bin_width_freedman_diaconis",
    "bandwidth_scott",
    "bandwidth_silverman",
    "kde_gaussian",
    "kde_gaussian_cdf",
    "autocovariance_biased",
    "autocovariance_unbiased",
    "autocorrelation_biased",
    "autocorrelation_unbiased",
    "ljung_box",
];

fn number(name: &str) -> u32 {
    let at = ricemath_descriptive_stats_wasm::FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(name))
        .expect("function listed");
    u32::try_from(at).expect("small index")
}

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().expect("number")).collect()
}

/// Options after the data: `key=value` pairs separated by `;`, in the order of the C call.
fn options(aux: &str) -> Vec<f64> {
    if aux == "-" {
        return Vec::new();
    }
    aux.split(';')
        .map(|p| p.split('=').nth(1).expect("value").parse().expect("number"))
        .collect()
}

fn rows(file: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(format!("../tests/data/{file}.tsv"))
        .expect("data file")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

#[test]
fn replay_oracle_rows() {
    let mut seen = [0_usize; 12];
    for file in ["histogram", "autocorr"] {
        for f in rows(file) {
            let Some(at) = GROUPS.iter().position(|g| *g == f[0]) else {
                continue;
            };
            let mut args = list(&f[1]);
            args.extend(options(&f[2]));
            let mut got = Vec::new();
            call::<f64>(number(&f[0]), &args, &mut got).expect("valid row");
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
    }
    assert!(
        seen.iter().all(|n| *n > 0),
        "every function has rows: {seen:?}"
    );
}

#[test]
fn invalid_inputs_report_the_field() {
    for (name, args, field) in [
        ("bin_width_scott", vec![f64::NAN, 1.0], "data"),
        ("kde_gaussian", vec![1.0, 2.0, 0.0, 1.0], "bandwidth"),
        (
            "autocorrelation_biased",
            vec![1.0, 2.0, 3.0, 9.0],
            "max_lag",
        ),
        ("ljung_box", vec![1.0, 2.0, 3.0, 0.0], "max_lag"),
    ] {
        let mut out = vec![99.0];
        let Err(Fault::Core(e)) = call::<f64>(number(name), &args, &mut out) else {
            panic!("{name} must fail")
        };
        assert!(out.is_empty(), "{name} clears the result");
        let text = format!("{e:?}");
        assert!(text.contains(field), "{name}: {text}");
    }
}
