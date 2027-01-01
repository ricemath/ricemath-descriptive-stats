//! Fixed-seed laws for ANOVA, autocorrelation, categorical, censored, Fisher and histogram modules.
#![cfg(test)]

use ricemath_descriptive_stats::autocorr::*;
use ricemath_descriptive_stats::histogram::*;
use ricemath_descriptive_stats::*;

const MODULES: [&str; 6] = [
    "anova",
    "autocorr",
    "categorical",
    "censored",
    "fisher",
    "histogram",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
