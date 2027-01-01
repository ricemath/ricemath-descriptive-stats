//! Documents agree on the running percentiles and histograms in Go and JavaScript:
//! the function page, README, CHANGELOG, the two user pages and the lists of missing functions.

use std::fs;

const NAMES: [&str; 3] = ["RunningHistogram", "QuantileSketch", "push_slice_skipping"];

fn read(path: &str) -> String {
    if path == "CHANGELOG.md" {
        let out = std::process::Command::new("python3")
            .args(["-I", "tools/parts.py", "--show", path])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .output()
            .unwrap();
        assert!(out.status.success(), "parts.py --show {path}");
        return String::from_utf8(out.stdout).unwrap();
    }
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn function_page_lists_the_new_names() {
    let page = read("docs/pages/functions.md");
    for (n, go, js) in [
        (
            "RunningHistogram",
            "NewRunningHistogram",
            "RunningHistogram",
        ),
        ("QuantileSketch", "NewQuantileSketch", "QuantileSketch"),
        (
            "push_slice_skipping",
            "PushSliceSkipping",
            "pushSliceSkipping",
        ),
    ] {
        assert!(page.contains(n), "{n}");
        assert!(page.contains(go) && page.contains(js), "{go} {js}");
    }
}

#[test]
fn readme_and_changelog_name_the_new_types() {
    for path in ["README.md", "CHANGELOG.md"] {
        let t = read(path);
        assert!(
            t.contains("Go and JavaScript") || (t.contains("Go (") && t.contains("JavaScript (")),
            "{path}"
        );
        assert!(
            t.contains("RunningHistogram") && t.contains("QuantileSketch"),
            "{path}"
        );
    }
}

#[test]
fn user_pages_have_the_example() {
    for (path, out) in [
        ("docs/go.md", "ExampleQuantileSketch"),
        ("docs/wasm.md", "the running quantile example"),
    ] {
        let t = read(path);
        assert!(
            t.contains(&format!(
                "<!-- expected output of {out} -->\n```text\n100 true true\n```"
            )),
            "{path}"
        );
    }
}

#[test]
fn missing_lists_agree_with_the_languages() {
    for path in [
        "docs/ada.md",
        "docs/excel.md",
        "docs/c-api.md",
        "docs/perl.md",
        "docs/python.md",
        "cobol/README.md",
        "csharp/README.md",
        "r/README.md",
    ] {
        let t = read(path);
        let (_, list) = t
            .split_once("## Missing: running percentiles and histograms")
            .unwrap_or_else(|| panic!("{path}"));
        for n in NAMES {
            assert!(list.contains(n), "{path} {n}");
        }
    }
    let java = read("java/README.md");
    assert!(!java.contains("## Missing: running percentiles"));
    let (_, running) = java
        .split_once("## Running percentiles and histograms")
        .expect("Java running percentile documentation");
    for name in ["RunningHistogram", "QuantileSketch", "pushArraySkipping"] {
        assert!(running.contains(name), "java/README.md {name}");
    }
    for path in ["docs/go.md", "docs/wasm.md"] {
        assert!(
            !read(path).contains("## Missing: running percentiles"),
            "{path}"
        );
    }
}

#[test]
fn fortran_and_matlab_have_the_new_functions() {
    for path in ["docs/matlab.md", "fortran/README.md"] {
        let t = read(path);
        assert!(!t.contains("## Missing: running percentiles"), "{path}");
        assert!(
            t.contains("## Running percentiles and histograms"),
            "{path}"
        );
    }
    let page = read("docs/pages/functions.md");
    for lang in ["Fortran", "MATLAB"] {
        assert!(
            page.contains(&format!("Java, C#, {lang}")) || page.contains(lang),
            "{lang}"
        );
    }
    assert!(page.contains("Python, R, Java, C#, Fortran and MATLAB call it"));
    let readme = read("README.md");
    assert!(readme.contains("Fortran and MATLAB have both types"));
}
