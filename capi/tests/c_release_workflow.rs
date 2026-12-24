//! Text checks of `.github/workflows/c-release.yml` and `docs/c-api.md`.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_default()
}

fn check_workflow(w: &str) -> Result<(), String> {
    for needle in ["'v*'", "'c-v*'", "workflow_dispatch:", "SHA256SUMS.txt"] {
        if !w.contains(needle) {
            return Err(format!("missing {needle}"));
        }
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !w.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for line in w.lines() {
        if let Some(pos) = line.find("uses:") {
            let spec = line[pos + 5..].trim();
            let (_, sha) = spec.split_once('@').ok_or("uses without @")?;
            let sha = sha.split_whitespace().next().unwrap_or("");
            if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("unpinned: {line}"));
            }
        }
    }
    let release = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") {
        return Err("release not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_passes_checks() {
    check_workflow(&read(".github/workflows/c-release.yml")).unwrap();
}

#[test]
fn workflow_fails_when_release_not_gated() {
    let w = read(".github/workflows/c-release.yml")
        .replace("github.event_name == 'push'", "github.event_name != 'x'");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_fails_when_pin_removed() {
    let w = read(".github/workflows/c-release.yml").replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-descriptive-stats/releases"));
    assert!(d.contains("ricemath-descriptive-stats-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}

#[test]
fn workflow_has_ten_matrix_entries_and_level_rules() {
    let w = read(".github/workflows/c-release.yml");
    let matrix = w.split("    runs-on:").next().unwrap();
    assert_eq!(matrix.matches("          - target:").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    assert_eq!(matrix.matches("level: x86-64-v3").count(), 2);
    assert_eq!(matrix.matches("level: x86-64-v4").count(), 2);
    assert!(matrix.contains("target: aarch64-pc-windows-msvc"));
    assert!(matrix.contains("os: windows-11-arm"));
    assert!(w.contains("-C target-cpu={0} -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
    assert!(w.contains("RICEMATH_STATS_LIB"));
    assert!(w.contains("built and not run"));
}

#[test]
fn docs_have_archive_table_with_normal_first() {
    let d = read("docs/c-api.md");
    let normal = d
        .find("| `ricemath-descriptive-stats-capi-<version>-<target>` |")
        .unwrap();
    let v3 = d.find("-x86-64-v3` |").unwrap();
    assert!(normal < v3);
    assert!(d.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
