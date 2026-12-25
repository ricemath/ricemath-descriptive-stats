//! The Linux wheels of `.github/workflows/wheels.yml` build in a manylinux or musllinux image, and the
//! gate check of the workflow (`tools/check_pypi_publish.py`) refuses a Linux build without one.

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

/// True when python3 starts. Otherwise print a SKIP reason: this test needs python3.
fn python_starts(case: &str) -> bool {
    let started = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg("pass")
        .output()
        .is_ok();
    if !started {
        println!("SKIP {case}: python3 cannot start");
    }
    started
}

/// Runs the gate check on `text` and requires a failure that names `runner`.
fn assert_refused(case: &str, text: &str, runner: &str) -> TestResult {
    assert_ne!(text, workflow()?, "{case}: the workflow was not changed");
    if !python_starts(case) {
        return Ok(());
    }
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
fn linux_builds_run_in_manylinux_and_musllinux_images() -> TestResult {
    let text = workflow()?;
    for fault in [
        "--compatibility linux",
        "manylinux: \"off\"",
        "container: \"off\"",
    ] {
        assert!(!text.contains(fault), "{fault}");
    }
    for image in [
        "quay.io/pypa/manylinux2014_x86_64",
        "quay.io/pypa/manylinux2014_aarch64",
        "quay.io/pypa/manylinux2014_i686",
        "quay.io/pypa/musllinux_1_2_x86_64",
        "quay.io/pypa/musllinux_1_2_aarch64",
    ] {
        assert!(text.contains(image), "{image}");
    }
    Ok(())
}

#[test]
fn c_library_goes_into_the_wheel_before_maturin_runs() -> TestResult {
    let text = workflow()?;
    assert_eq!(
        text.matches(r#"mkdir -p "python/$LIB_PYTHON_PACKAGE/_lib""#)
            .count(),
        3,
        "the build job twice and the free-threaded job once; the sdist job copies no C library"
    );
    assert_eq!(text.matches("maturin build --release --locked").count(), 3);
    Ok(())
}

#[test]
fn replay_step_runs_this_librarys_own_replay_test() -> TestResult {
    let text = workflow()?;
    assert!(text.contains("LIB_REPLAY_EXAMPLE: fixture_results"));
    assert_eq!(text.matches("python/tests/test_replay.py").count(), 3);
    assert!(!text.contains("catalog"));
    assert!(!text.contains("wheel_replay.py"));
    Ok(())
}

#[test]
fn workflows_name_no_other_repository_and_no_retired_or_native_flags() -> TestResult {
    let folder = Path::new(ROOT).join(".github/workflows");
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "yml") {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        for line in text.lines() {
            if let Some((_, action)) = line.split_once("uses:") {
                assert!(!action.contains("/.github/workflows/"), "{path:?}: {line}");
            }
            assert!(
                !line.contains("macos-13") && !line.contains("macos-14"),
                "{path:?}: {line}"
            );
            assert!(
                !line.contains("march=native") && !line.contains("target-cpu=native"),
                "{path:?}: {line}"
            );
        }
    }
    Ok(())
}

#[test]
fn check_refuses_an_ubuntu_matrix_entry_without_an_image() -> TestResult {
    let text = workflow()?.replace(
        "image: \"quay.io/pypa/manylinux2014_aarch64\"",
        "image: \"\"",
    );
    assert_refused("no-image", &text, "ubuntu-24.04-arm")
}

#[test]
fn check_refuses_the_linux_compatibility_argument() -> TestResult {
    let text = workflow()?.replace(
        "maturin build --release",
        "maturin build --compatibility linux --release",
    );
    assert_refused("linux-tag", &text, "ubuntu-24.04")
}

#[test]
fn check_and_its_self_test_pass_on_the_real_workflow() -> TestResult {
    if !python_starts("self-test") {
        return Ok(());
    }
    let output = gate_check(Path::new(ROOT), &["--self-test"])?;
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{message}");
    Ok(())
}

// Given the template workflows, when adapted, then each library name comes from env.
#[test]
fn workflow_library_names_come_from_env() -> TestResult {
    let text = workflow()?;
    assert!(text.contains("  LIB_CAPI_FILE: ricemath_descriptive_stats_capi\n"));
    let build = text.split("\njobs:\n").nth(1).ok_or("no jobs")?;
    let build = build.split("\n  publish:\n").next().ok_or("no build")?;
    assert!(!build.contains("python/pyrmathstats/"));
    for file in ["release-ci.yml", "c-release.yml"] {
        let source =
            fs::read_to_string(Path::new(ROOT).join("docs/sources/ci-template").join(file))?;
        let expected = source
            .replace("ricemath_roots", "ricemath_descriptive_stats")
            .replace("ricemath-roots", "ricemath-descriptive-stats")
            .replace("pyrmathroots", "pyrmathstats")
            .replace("catalog_results", "fixture_results");
        let actual = fs::read_to_string(Path::new(ROOT).join(".github/workflows").join(file))?;
        assert_eq!(actual, expected, "{file}");
    }
    let doc = fs::read_to_string(Path::new(ROOT).join("docs/ci-template.md"))?;
    for value in [
        "ricemath-descriptive-stats",
        "ricemath_descriptive_stats_capi",
        "ricemath_descriptive_stats.h",
        "pyrmathstats",
    ] {
        assert!(doc.contains(value), "missing document value {value}");
    }
    Ok(())
}

#[test]
fn sdist_and_free_threaded_jobs_upload_extra_artifacts_only() -> TestResult {
    let text = workflow()?;
    assert!(text.contains("name: extra-sdist"));
    assert!(text.contains("name: extra-freethreaded-${{ matrix.python }}-${{ matrix.os }}"));
    assert!(text.contains("pattern: wheels-*"));
    assert!(text.contains("tools/python/sdist_install_check.sh sdist-out"));
    assert!(text.contains("--no-default-features --features free-threaded"));
    Ok(())
}
