//! Given the built C library, the Python and Perl bindings of the histogram, autocorrelation and
//! regression functions match the reference files of `tests/data/`.

use std::path::Path;
use std::process::Command;

/// Return true when the command runs and exits 0.
fn runs(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .is_ok_and(|output| output.status.success())
}

/// The built C library, or `None` when this machine has not built it.
fn library(root: &Path) -> Option<std::path::PathBuf> {
    let path = root.join("target/release/libricemath_descriptive_stats_capi.so");
    path.is_file().then_some(path)
}

#[test]
fn python_functions_match_the_reference_files() {
    // Given the library, when pytest replays the data files, then every row is in its bound.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(library) = library(root) else {
        println!("SKIP python_functions_match_the_reference_files: no built C library");
        return;
    };
    if !runs("python3", &["-I", "-c", "import pytest"]) {
        println!("SKIP python_functions_match_the_reference_files: pytest is missing");
        return;
    }
    let output = Command::new("python3")
        .args(["-m", "pytest", "-q", "-p", "no:cacheprovider"])
        .arg("python/tests/test_missing_functions.py")
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_STATS_LIB", &library)
        .output()
        .expect("python3 runs pytest");
    assert!(
        output.status.success(),
        "Python reference test failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn perl_functions_match_the_reference_files() {
    // Given the library, when prove runs the Perl test, then every row is in its bound.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(library) = library(root) else {
        println!("SKIP perl_functions_match_the_reference_files: no built C library");
        return;
    };
    if !runs("perl", &["-MFFI::Platypus", "-MTest2::V0", "-e", "1"]) {
        println!(
            "SKIP perl_functions_match_the_reference_files: FFI::Platypus or Test2::V0 is missing"
        );
        return;
    }
    let output = Command::new("perl")
        .args(["-I", "perl/lib", "perl/t/04-analysis.t"])
        .current_dir(root)
        .env("RICEMATH_STATS_LIB", &library)
        .output()
        .expect("perl runs the test");
    assert!(
        output.status.success(),
        "Perl reference test failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
