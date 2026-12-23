//! Given python3 with pytest and the built C library, the Python fixture replay passes.

use std::path::Path;
use std::process::Command;

/// Return true when `python3 -c <code>` runs and exits 0.
fn python_runs(code: &str) -> bool {
    Command::new("python3")
        .args(["-I", "-c", code])
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn python_replays_values_files_error_classes_and_stub_names() {
    // Given the built C library, when the Python replay runs, then every row is in its bound.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let library = root.join("target/release/libricemath_descriptive_stats_capi.so");
    if !python_runs("import pytest") || !library.is_file() {
        println!(
            "SKIP python_replays_values_files_error_classes_and_stub_names: python3 with pytest or {} is missing",
            library.display()
        );
        return;
    }
    let output = Command::new("python3")
        .args(["-m", "pytest", "-q", "-s", "-p", "no:cacheprovider"])
        .arg("python/tests/test_fixture_replay.py")
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_STATS_LIB", &library)
        .output()
        .expect("python3 runs pytest");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "Python replay failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for name in ["values.tsv", "values_f32.tsv"] {
        let line = format!("{name}: ");
        assert!(
            stdout
                .lines()
                .any(|l| l.starts_with(&line) && l.contains(" rows replayed")),
            "no row count for {name}:\n{stdout}"
        );
    }
    assert!(stdout.contains("4 passed"), "{stdout}");
}
