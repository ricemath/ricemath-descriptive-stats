//! Text checks of `.github/workflows/c-release.yml` and `docs/c-api.md`.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).expect("file must be readable")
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
