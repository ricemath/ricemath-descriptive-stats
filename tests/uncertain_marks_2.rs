//! The list of number forms has no `uncertain: to do` mark for the 17 functions of task STATS-UNCERTAIN-REST-2.
#![cfg(test)]

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 17] = [
    ("anova", "anova_one_way"),
    ("anova", "anova_one_way_from_summary"),
    ("anova", "kruskal_wallis"),
    ("autocorr", "autocorrelation_biased"),
    ("autocorr", "autocorrelation_unbiased"),
    ("autocorr", "autocovariance_biased"),
    ("autocorr", "autocovariance_unbiased"),
    ("autocorr", "ljung_box"),
    ("categorical", "chi_square_gof"),
    ("categorical", "g_test_gof"),
    ("censored", "generalized_kendall"),
    ("censored", "kaplan_meier"),
    ("censored", "kaplan_meier_mean"),
    ("censored", "logrank_test"),
    ("correlation", "kendall_tau_b"),
    ("correlation", "kendall_tau_b_merge"),
    ("correlation", "pearson"),
];

#[test]
fn no_function_of_the_task_has_the_mark_to_do() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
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
        let reason = row.split('\t').next_back().unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
