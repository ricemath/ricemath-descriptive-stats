//! Checks that the user pages name the ratio-of-means functions and say how an absent limit is shown.

use std::fs;
use std::path::Path;

fn read(p: &str) -> String {
    if p == "CHANGELOG.md" {
        let out = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", p])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(out.status.success(), "parts.py --show {p}");
        return String::from_utf8(out.stdout).unwrap();
    }
    fs::read_to_string(p).unwrap_or_else(|_| panic!("read {p}"))
}

/// Given the user page of each language, when checked, then it names the three functions.
#[test]
fn user_pages_name_the_three_functions() {
    let pages: [(&str, [&str; 3]); 4] = [
        (
            "docs/go.md",
            [
                "RatioOfMeans",
                "RatioOfMeansFromSummary",
                "RatioOfMeansPaired",
            ],
        ),
        (
            "docs/ada.md",
            [
                "Ratio_Of_Means",
                "Ratio_Of_Means_From_Summary",
                "Ratio_Of_Means_Paired",
            ],
        ),
        (
            "docs/wasm.md",
            [
                "ratioOfMeans",
                "ratioOfMeansFromSummary",
                "ratioOfMeansPaired",
            ],
        ),
        (
            "go/README.md",
            [
                "RatioOfMeans",
                "RatioOfMeansFromSummary",
                "RatioOfMeansPaired",
            ],
        ),
    ];
    for (path, names) in pages {
        let text = read(path);
        for n in names {
            assert!(
                text.contains(&format!("`{n}`")) || text.contains(n),
                "{path} lacks {n}"
            );
        }
    }
    let excel = read("docs/excel.md");
    for n in [
        "STATS.RATIO_OF_MEANS(",
        "STATS.RATIO_OF_MEANS_FROM_SUMMARY(",
        "STATS.RATIO_OF_MEANS_PAIRED(",
    ] {
        assert!(excel.contains(n), "docs/excel.md lacks {n}");
    }
}

/// Given the user page of each language, when a reader looks for an absent limit, then the page says how it is shown.
#[test]
fn user_pages_show_the_absent_limit() {
    assert!(read("docs/go.md").contains("NaN"));
    assert!(read("docs/ada.md").contains("no component"));
    assert!(read("docs/wasm.md").contains("`null`"));
    assert!(read("docs/excel.md").contains("#N/A"));
}

/// Given docs/pages/functions.md and the guide, when checked, then they list the languages and the three forms.
#[test]
fn functions_page_and_guide_list_the_forms() {
    let f = read("docs/pages/functions.md");
    let g = read("docs/guide/ratio-of-means.md");
    for t in [&f, &g] {
        for n in [
            "RatioOfMeans",
            "Ratio_Of_Means",
            "ratioOfMeans",
            "STATS.RATIO_OF_MEANS",
            "#N/A",
        ] {
            assert!(t.contains(n), "missing {n}");
        }
    }
    for n in [
        "Raw samples",
        "Summary numbers",
        "Paired samples",
        "absent-limit rule",
    ] {
        assert!(g.contains(n), "guide lacks {n}");
    }
}

/// Given CHANGELOG.md, when checked, then one entry names the functions of the four languages.
#[test]
fn changelog_has_one_entry() {
    let c = read("CHANGELOG.md");
    let n = c
        .lines()
        .filter(|l| l.contains("`Ratio_Of_Means`") && l.contains("`ratioOfMeans`"))
        .count();
    assert_eq!(n, 1);
}

/// Given the excel directory does not exist, when the pages are checked, then no page claims an Excel function.
#[test]
fn excel_claim_needs_the_directory() {
    if !Path::new("excel").is_dir() {
        for p in [
            "docs/pages/functions.md",
            "docs/guide/ratio-of-means.md",
            "CHANGELOG.md",
        ] {
            assert!(
                !read(p).contains("STATS.RATIO_OF_MEANS"),
                "{p} claims Excel"
            );
        }
    }
}
