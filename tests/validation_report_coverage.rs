//! Given the functions that `docs/pages/functions.md` documents, when the report is read, then
//! each of them is in `docs/validation-report.json`, in `NOT_IN_REPORT` with a reason; and the sentences about the report are true.
use std::collections::BTreeSet;
use std::fs;

/// Functions with no reference rows: a property or an exact case checks them, so no page
/// calls them checked against reference values.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "compare_two_groups",
        "no reference rows: checked by worked examples and by equality with the direct calls",
    ),
    (
        "describe_sample",
        "no reference rows: checked by worked examples and by equality with the direct calls",
    ),
    (
        "compare_paired",
        "no reference rows: checked by worked examples and by equality with the direct calls",
    ),
    (
        "expected_counts",
        "no reference rows: checked by the row and column sums",
    ),
    (
        "chi_square_gof_uniform",
        "no reference rows: equals chi_square_gof with equal expected counts",
    ),
    (
        "anderson_darling_one_sample",
        "no reference rows: checked by properties and error cases",
    ),
    (
        "anderson_darling_k_sample",
        "no reference rows: checked by properties and error cases",
    ),
    (
        "kolmogorov_sf",
        "no reference rows: checked against direct series sums in the test",
    ),
    (
        "kuiper_sf",
        "no reference rows: checked against direct series sums in the test",
    ),
    (
        "ks_one_sample",
        "no reference rows: checked by exact cases and enumeration",
    ),
    (
        "ks_two_sample",
        "no reference rows: checked by enumeration of all orders",
    ),
    (
        "kuiper_one_sample",
        "no reference rows: checked by phase invariance and exact cases",
    ),
    (
        "kuiper_two_sample",
        "no reference rows: checked by enumeration and ties",
    ),
    (
        "ks_one_sample_work_len",
        "helper: returns a buffer length, no reference values",
    ),
    (
        "kaplan_meier_quantile",
        "no reference rows: checked by hand cases on the estimate",
    ),
    (
        "fit_work_len",
        "helper: returns a buffer length, no reference values",
    ),
    (
        "theil_sen_work_len",
        "helper: returns a buffer length, no reference values",
    ),
    (
        "ratio_of_means",
        "not in the report: checked by oracle rows in tests/data/ratio.tsv and by seeded coverage",
    ),
    (
        "ratio_of_means_from_summary",
        "not in the report: checked by oracle rows in tests/data/ratio.tsv and by seeded coverage",
    ),
    (
        "ratio_of_means_paired",
        "not in the report: checked by oracle rows in tests/data/ratio.tsv and by seeded coverage",
    ),
];

fn text(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn public_functions() -> BTreeSet<String> {
    let dir = format!("{}/src", env!("CARGO_MANIFEST_DIR"));
    let mut out = BTreeSet::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "rs") {
            for line in fs::read_to_string(path).unwrap().lines() {
                if let Some(rest) = line.strip_prefix("pub fn ") {
                    out.insert(rest.split(['<', '(']).next().unwrap().to_owned());
                }
            }
        }
    }
    out
}

fn documented() -> BTreeSet<String> {
    let public = public_functions();
    text("docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|h| h.trim().to_owned())
        .filter(|h| public.contains(h))
        .collect()
}

fn reported() -> BTreeSet<String> {
    text("docs/validation-report.json")
        .split('"')
        .filter_map(|s| s.strip_suffix(".f64").or_else(|| s.strip_suffix(".f32")))
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_documented_function_is_reported_or_listed_with_a_reason() {
    let (report, docs) = (reported(), documented());
    assert!(docs.len() > 100, "the page has the function sections");
    let not_in: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|(n, _)| *n).collect();
    for (name, reason) in NOT_IN_REPORT {
        assert!(reason.len() >= 10, "{name}: a reason is required");
    }
    for name in &docs {
        let n = name.as_str();
        let places = usize::from(report.contains(n)) + usize::from(not_in.contains(n));
        assert!(places >= 1, "{name} is not in the report or NOT_IN_REPORT");
        assert!(places == 1, "{name} is in the report and in NOT_IN_REPORT");
    }
    for name in &not_in {
        assert!(
            docs.contains(*name),
            "{name} is listed but has no section on the page"
        );
    }
    for name in &report {
        assert!(
            docs.contains(name),
            "{name} is in the report but has no section on the page"
        );
    }
}

fn total(field: &str, kind: &str) -> u64 {
    text("docs/validation-report.json")
        .lines()
        .flat_map(|l| l.split("}, "))
        .filter(|e| e.contains(&format!(".{kind}\"")))
        .map(|e| {
            let rest = e.split(&format!("\"{field}\": ")).nth(1).unwrap();
            rest.split([',', '}'])
                .next()
                .unwrap()
                .trim()
                .parse::<u64>()
                .unwrap()
        })
        .sum()
}

fn grouped(n: u64) -> String {
    let s = n.to_string();
    if s.len() > 3 {
        format!("{},{}", &s[..s.len() - 3], &s[s.len() - 3..])
    } else {
        s
    }
}

#[test]
fn the_readme_numbers_are_the_numbers_of_the_report() {
    let readme = text("README.md");
    let want = format!(
        "records {} `f32` and {} `f64` value rows. All {} `f32` and {} `f64` rows that expect an error matched.",
        grouped(total("value_rows", "f32")),
        grouped(total("value_rows", "f64")),
        grouped(total("error_rows", "f32")),
        grouped(total("error_rows", "f64")),
    );
    assert!(readme.contains(&want), "README: {want}");
    assert_eq!(total("error_rows", "f32"), total("errors_matched", "f32"));
    assert_eq!(total("error_rows", "f64"), total("errors_matched", "f64"));
    let route_x = format!(
        "{} `f32` and {} `f64` rows",
        grouped(total("route_x_rows", "f32")),
        grouped(total("route_x_rows", "f64"))
    );
    assert!(readme.contains(&route_x), "README: {route_x}");
}

#[test]
fn no_page_gives_a_false_number_of_reported_functions() {
    for path in [
        "README.md",
        "docs/excel.md",
        "docs/matlab.md",
        "docs/pages/functions.md",
    ] {
        assert!(
            !text(path).contains("covers the original 25 functions"),
            "{path}: old sentence"
        );
    }
}
