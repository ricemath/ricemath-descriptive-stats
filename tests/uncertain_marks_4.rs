//! The list of number forms has no `uncertain: to do` mark for the 16 functions of task STATS-UNCERTAIN-REST-4.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 16] = [
    ("moments", "mean"),
    ("moments", "variance"),
    ("moments", "skewness"),
    ("moments", "kurtosis"),
    ("moments", "weighted_mean"),
    ("moments", "weighted_variance"),
    ("moments", "weighted_variance_frequency"),
    ("moments", "weighted_variance_reliability"),
    ("order", "rank"),
    ("p_adjust", "p_adjust"),
    ("regression", "linear_fit"),
    ("regression", "linear_fit_origin"),
    ("regression", "linear_fit_weighted"),
    ("regression", "multi_fit"),
    ("scale", "qn"),
    ("scale", "sn"),
];

#[test]
fn no_function_of_the_task_has_the_mark_to_do() {
    let root = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR")
            .expect("Cargo supplies the repository root at run time"),
    );
    let dir = root.join("docs").join("number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let path = dir.join(format!("{module}.tsv"));
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{module}.tsv: {e}"));
        let row = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line absent"));
        assert!(
            row.split('\t')
                .next_back()
                .unwrap_or("")
                .contains("uncertain: ")
                && !row.contains("to do"),
            "{module}::{name}: the mark `to do` is not a reason"
        );
        let reason = row.split('\t').next_back().unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
