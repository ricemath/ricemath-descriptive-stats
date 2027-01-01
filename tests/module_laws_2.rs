//! Fixed-seed laws for robust location, scale, t tests, variance tests and Wilcoxon.
#![cfg(test)]

const MODULES: [&str; 5] = [
    "location",
    "scale",
    "t_tests",
    "variance_tests",
    "wilcoxon",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_2.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
