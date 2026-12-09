//! The Linux wheels of `.github/workflows/wheels.yml` get a manylinux tag, and the gate check of the
//! workflow (`tools/check_pypi_publish.py`) refuses a Linux build with manylinux off.

use core::error::Error;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn workflow() -> std::io::Result<String> {
    fs::read_to_string(Path::new(ROOT).join(".github/workflows/wheels.yml"))
}

/// Runs the gate check in `folder`, which holds its own `.github/workflows/wheels.yml`.
fn gate_check(folder: &Path, args: &[&str]) -> std::io::Result<Output> {
    Command::new("python3")
        .arg("-I")
        .arg(Path::new(ROOT).join("tools/check_pypi_publish.py"))
        .args(args)
        .current_dir(folder)
        .output()
}

/// Runs the gate check on `text` and requires a failure that names `runner`.
fn assert_refused(case: &str, text: &str, runner: &str) -> TestResult {
    assert_ne!(text, workflow()?, "{case}: the workflow was not changed");
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(case);
    fs::create_dir_all(folder.join(".github/workflows"))?;
    fs::write(folder.join(".github/workflows/wheels.yml"), text)?;
    let output = gate_check(&folder, &[])?;
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{case}: the check passed");
    assert!(message.contains(runner), "{case}: {message}");
    Ok(())
}

#[test]
fn linux_builds_use_manylinux_and_build_the_c_library_inside() -> TestResult {
    let text = workflow()?;
    for fault in [
        "--compatibility linux",
        "manylinux: \"off\"",
        "container: \"off\"",
    ] {
        assert!(!text.contains(fault), "{fault}");
    }
    let step = text
        .split_once("PyO3/maturin-action@")
        .and_then(|(_, rest)| rest.split_once("--out ../wheelhouse"))
        .map(|(step, _)| step)
        .ok_or("no maturin step")?;
    assert!(step.contains("manylinux: auto"));
    let (_, script) = step
        .split_once("before-script-linux: |")
        .ok_or("no before-script-linux")?;
    assert!(script.contains("cargo build --release --locked -p ricemath-descriptive-stats-capi"));
    assert!(script.contains("--manifest-path ../Cargo.toml"));
    assert!(script.contains("mkdir -p pyrmathstats/_lib"));
    assert!(script.contains("${{ matrix.library }}\" pyrmathstats/_lib/"));
    Ok(())
}

#[test]
fn host_build_of_the_c_library_skips_linux() -> TestResult {
    let text = workflow()?;
    let step = "- name: C library into pyrmathstats/_lib\n        if: runner.os != 'Linux'\n";
    assert!(text.contains(step));
    assert_eq!(text.matches("cargo build ").count(), 2);
    Ok(())
}

#[test]
fn check_refuses_manylinux_off_on_the_maturin_step() -> TestResult {
    let text = workflow()?.replace("manylinux: auto", "manylinux: \"off\"");
    assert_refused("step-off", &text, "ubuntu-24.04")
}

#[test]
fn check_refuses_manylinux_off_in_an_ubuntu_matrix_entry() -> TestResult {
    let entry = "- os: ubuntu-24.04-arm\n";
    let off = format!("{entry}            manylinux: \"off\"\n");
    let text = workflow()?.replace(entry, &off);
    assert_refused("matrix-off", &text, "ubuntu-24.04-arm")
}

#[test]
fn check_refuses_the_linux_compatibility_argument() -> TestResult {
    let text = workflow()?.replace("args: --release", "args: --compatibility linux --release");
    assert_refused("linux-tag", &text, "ubuntu-24.04")
}

#[test]
fn check_and_its_self_test_pass_on_the_real_workflow() -> TestResult {
    let output = gate_check(Path::new(ROOT), &["--self-test"])?;
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{message}");
    Ok(())
}
