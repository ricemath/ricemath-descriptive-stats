//! Text checks of `.github/workflows/release-ci.yml`: each of the three jobs tests the core crate from the
//! unpacked package, as a user gets it.

use std::fs;
use std::path::PathBuf;

fn workflow() -> String {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml");
    fs::read_to_string(path).unwrap_or_default()
}

/// The text of one job: from its key to the next job key.
fn job(text: &str, name: &str) -> String {
    let Some(start) = text.find(&format!("\n  {name}:\n")) else {
        return String::new();
    };
    let rest = &text[start + 1..];
    // The next key at the indent of a job ends this job.
    let end = rest
        .match_indices("\n  ")
        .map(|(at, _)| at)
        .find(|&at| rest[at + 3..].starts_with(|c: char| c != ' ' && c != '\n'))
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

fn tests_the_unpacked_package(body: &str) {
    assert!(
        body.contains("cargo package --no-verify --allow-dirty --locked"),
        "packs the crate"
    );
    assert!(body.contains("tar -xzf"), "unpacks the crate");
    assert!(
        body.contains("\"$LIB_CRATE\"-*"),
        "uses the crate name variable"
    );
}

// Given release-ci.yml, when the three jobs are read, then each one tests the unpacked package.
#[test]
fn each_job_tests_the_unpacked_package() {
    let text = workflow();
    assert!(!text.is_empty(), "release-ci.yml is read");
    for name in ["native", "musl", "emulated"] {
        tests_the_unpacked_package(&job(&text, name));
    }
    assert!(job(&text, "native").contains(
        "CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/package-test\" cargo test --release)"
    ));
    assert!(job(&text, "musl").contains("cargo test --release)"));
    assert!(job(&text, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
}

// Given release-ci.yml, when the native and Alpine jobs are read, then each checks for exactly one .crate file.
#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    let text = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

// Given release-ci.yml, when the native job is read, then the Windows path goes through cygpath.
#[test]
fn windows_path_goes_through_cygpath() {
    let native = job(&workflow(), "native");
    assert!(native.contains(
        "if [ \"$RUNNER_OS\" = Windows ]; then pkg_dir=\"$(cygpath -u \"$pkg_dir\")\"; fi"
    ));
}
