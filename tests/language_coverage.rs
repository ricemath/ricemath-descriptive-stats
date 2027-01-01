//! Coverage of the C header by the Ada folder (ECDF tests) and the COBOL folder (fit functions).
//! The test reads `capi/include/ricemath_descriptive_stats.h` and fails with the name of each
//! function that its language folder does not have, unless the function is in a list of
//! exceptions that gives a reason.

use std::fs;
use std::path::Path;

const HEADER: &str = "capi/include/ricemath_descriptive_stats.h";

/// Functions of the header whose names start with one of `prefixes`, without `rm_stats_` and
/// without the `_f32` twins.
fn header_names(header: &str, prefixes: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for part in header.split("rm_stats_").skip(1) {
        let Some((name, rest)) = part.split_once('(') else {
            continue;
        };
        let plain = name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if plain
            && rest.len() > 1
            && !name.ends_with("_f32")
            && prefixes.iter().any(|p| name.starts_with(p))
            && !names.iter().any(|n| n == name)
        {
            names.push(name.to_owned());
        }
    }
    // The number forms of a language come with their own task: leave out `NAME_ratio` and
    // `NAME_i64` when `NAME` is there.
    let all = names.clone();
    names.retain(|n| {
        !["_ratio", "_i64"].iter().any(|e| {
            n.strip_suffix(e)
                .is_some_and(|base| all.iter().any(|a| a == base))
        })
    });
    names
}

/// The names that `text` does not contain, in the spelling made by `spell`, minus exceptions.
fn missing(
    names: &[String],
    text: &str,
    spell: fn(&str) -> String,
    exceptions: &[(&str, &str)],
) -> Vec<String> {
    names
        .iter()
        .filter(|n| !text.contains(&spell(n)))
        .filter(|n| {
            !exceptions
                .iter()
                .any(|(e, reason)| e == n && !reason.is_empty())
        })
        .cloned()
        .collect()
}

fn read_folder(dir: &str, extension: &str) -> String {
    let mut all = String::new();
    let entries = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(dir)).unwrap();
    for entry in entries {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some(extension) {
            all.push_str(&fs::read_to_string(&path).unwrap());
            all.push('\n');
        }
    }
    all
}

fn header_text() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(HEADER)).unwrap()
}

const ADA_PREFIXES: [&str; 13] = [
    "anderson_darling",
    "kolmogorov",
    "ks_",
    "kuiper",
    "histogram_",
    "kde_",
    "weighted_quantile",
    "weighted_median",
    "fisher_",
    "kaplan_meier",
    "logrank_",
    "generalized_kendall",
    "mann_whitney",
];
const COBOL_PREFIXES: [&str; 6] = [
    "linear_",
    "poly_fit",
    "multi_fit",
    "theil_sen",
    "fit_work_len",
    "theil_sen_work_len",
];

/// Ada names are not case sensitive: the spec holds `Ks_One_Sample` for `ks_one_sample`.
fn ada_spelling(name: &str) -> String {
    format!(" {}", name.to_ascii_lowercase())
}

fn cobol_spelling(name: &str) -> String {
    format!("\"rm_stats_{name}\"")
}

/// Ada functions that the folder cannot offer yet, each with its reason.
const ADA_EXCEPTIONS: [(&str, &str); 4] = [
    (
        "anderson_darling_sf",
        "the limit law is a contour integral of complex numbers; the Ada port of the complex part is a separate continuation row",
    ),
    (
        "anderson_darling_sf_at",
        "same contour integral as anderson_darling_sf",
    ),
    ("anderson_darling_one_sample", "uses anderson_darling_sf"),
    (
        "anderson_darling_k_sample",
        "uses the limit law of anderson_darling_sf",
    ),
];

#[test]
fn ada_folder_has_the_ecdf_functions() {
    let names = header_names(&header_text(), &ADA_PREFIXES);
    assert!(names.len() >= 12, "header names: {names:?}");
    let specs = read_folder("ada/src", "ads")
        .to_ascii_lowercase()
        .replace('\n', " ");
    let gaps = missing(&names, &specs, ada_spelling, &ADA_EXCEPTIONS);
    assert!(gaps.is_empty(), "Ada folder lacks: {gaps:?}");
}

#[test]
fn cobol_folder_has_the_fit_functions() {
    let names = header_names(&header_text(), &COBOL_PREFIXES);
    assert!(names.len() >= 9, "header names: {names:?}");
    let tests = read_folder("cobol/tests", "cob");
    let gaps = missing(&names, &tests, cobol_spelling, &[]);
    assert!(gaps.is_empty(), "COBOL folder lacks: {gaps:?}");
}

#[test]
fn a_folder_copy_without_a_function_fails_and_names_it() {
    let names = header_names(&header_text(), &COBOL_PREFIXES);
    let tests = read_folder("cobol/tests", "cob");
    let without = tests.replace("\"rm_stats_theil_sen\"", "\"rm_stats_other\"");
    assert_eq!(
        missing(&names, &without, cobol_spelling, &[]),
        ["theil_sen".to_owned()]
    );
    let specs = read_folder("ada/src", "ads")
        .to_ascii_lowercase()
        .replace('\n', " ");
    let ada_names = header_names(&header_text(), &ADA_PREFIXES);
    let cut = specs.replace(" kuiper_two_sample", " renamed");
    assert_eq!(
        missing(&ada_names, &cut, ada_spelling, &ADA_EXCEPTIONS),
        ["kuiper_two_sample".to_owned()]
    );
}

#[test]
fn an_exception_needs_a_reason() {
    assert!(ADA_EXCEPTIONS.iter().all(|(_, reason)| reason.len() > 20));
}
