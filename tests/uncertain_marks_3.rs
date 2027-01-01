//! The list of number forms has no `uncertain: to do` mark for the 17 functions of task STATS-UNCERTAIN-REST-3.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 17] = [
    ("correlation", "pearson_test"),
    ("correlation", "spearman"),
    ("correlation", "spearman_test"),
    ("ecdf_tests", "anderson_darling_k_sample"),
    ("ecdf_tests", "ks_two_sample"),
    ("ecdf_tests", "kuiper_two_sample"),
    ("histogram", "bandwidth_scott"),
    ("histogram", "bandwidth_silverman"),
    ("histogram", "bin_width_scott"),
    ("histogram", "bin_width_sturges"),
    ("histogram", "histogram_density"),
    ("histogram", "histogram_equal_density"),
    ("histogram", "histogram_weighted"),
    ("histogram", "histogram_weighted_density"),
    ("location", "hodges_lehmann"),
    ("location", "hodges_lehmann_shift"),
    ("mann_whitney", "mann_whitney"),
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
                .starts_with("uncertain: list input, use Monte Carlo of the caller"),
            "{module}::{name}: the list input needs the caller's Monte Carlo"
        );
        let reason = row.split('\t').next_back().unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
