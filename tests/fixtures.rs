//! Checks of the fixture files themselves: every function of the plan has value rows and
//! error rows in both files, the tolerance factors have their floor, every sample a row names
//! exists, and the hard cases of `PLAN.md` are there. This file reads the files with its own
//! small reader (it does not use `tests/common/`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

const FUNCTIONS: [&str; 25] = [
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
    "sn",
    "qn",
    "mann_whitney",
    "wilcoxon",
    "fisher_exact",
    "pearson",
    "spearman",
    "kendall_tau_b",
];

fn lines(name: &str) -> Vec<Vec<String>> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        text.starts_with("# generator: tools/oracle/gen_fixtures.py "),
        "{name}: header"
    );
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

fn field(row: &[String], i: usize) -> &str {
    row.get(i).map_or("", String::as_str)
}

#[test]
fn every_function_has_value_and_error_rows_in_both_files() {
    let names: BTreeSet<String> = lines("samples.tsv")
        .iter()
        .map(|r| field(r, 0).to_string())
        .collect();
    for file in ["values.tsv", "values_f32.tsv"] {
        let mut seen: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for row in lines(file) {
            assert_eq!(row.len(), 13, "{file}: {row:?}");
            let f = FUNCTIONS
                .iter()
                .find(|&&f| f == field(&row, 0))
                .copied()
                .unwrap_or("unknown");
            assert!(f != "unknown", "{file}: unknown function {row:?}");
            let k: u32 = field(&row, 11).parse().unwrap_or(0);
            assert!(k >= 16 && k.is_power_of_two(), "{file}: k {row:?}");
            let (samples, _) = field(&row, 1).split_once('/').unwrap_or(("?", "?"));
            for s in samples.split('+').filter(|s| *s != "-" && *s != "empty") {
                assert!(names.contains(s), "{file}: unknown sample {s}");
            }
            let e = seen.entry(f).or_default();
            if field(&row, 7) == "-" {
                e.0 += 1;
            } else {
                e.1 += 1;
            }
        }
        for f in FUNCTIONS {
            let (v, e) = seen.get(f).copied().unwrap_or_default();
            assert!(
                v > 0 && e > 0,
                "{file}: {f}: {v} value rows, {e} error rows"
            );
        }
    }
}

#[test]
fn hard_cases_are_there() {
    let rows = lines("values.tsv");
    let has = |f: &str, variant: &str, a1: &str, a2: &str| {
        rows.iter().any(|r| {
            field(r, 0) == f
                && field(r, 1) == variant
                && (a1.is_empty() || field(r, 2) == a1)
                && (a2.is_empty() || field(r, 3) == a2)
                && field(r, 7) == "-"
        })
    };
    // The exact product n p of the jump types (p = 0.1 and 0.3 with n = 10).
    assert!(has("quantile", "ten/-", "0.1", "1.0") && has("quantile", "ten/-", "0.3", "3.0"));
    // Cancellation of the one-pass variance, overflow and underflow of d^3 and d^4.
    assert!(has("variance", "offset/-", "1.0", ""));
    assert!(has("skewness", "big/-", "0.0", "") && has("kurtosis", "tiny/-", "1.0", ""));
    // Data near the largest value, signed zeros, ties.
    assert!(has("quantile", "huge/-", "0.5", "7.0") && has("median", "negzero/-", "", ""));
    assert!(has("rank", "ties/0", "0.0", ""));
    // Exact null distributions and the normal approximation with ties.
    assert!(has("mann_whitney", "mw_a.x+mw_a.y/p_value", "0.0", "0.0"));
    assert!(has(
        "mann_whitney",
        "mw_ties.x+mw_ties.y/p_value",
        "0.0",
        "1.0"
    ));
    assert!(has("wilcoxon", "wx_zeros/p_value", "2.0", "0.0"));
    assert!(has("fisher_exact", "-/p_value", "3.0", "3.0"));
}
