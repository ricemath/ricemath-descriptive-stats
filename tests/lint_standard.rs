//! Given lint-standard inputs, the checker accepts reasons and rejects hidden suppressions.

use std::process::Command;

fn python_check(script: &str) {
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs the standard-library lint checker");
    assert!(
        output.status.success(),
        "checker failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn reason_text_is_data_and_comments_do_not_supply_reasons() {
    // Given lint-like reason text, when parsed, then only real attributes count.
    python_check(
        r#"
import runpy
checker = runpy.run_path('tools/lint/check_lints.py')
faults = []
count = checker['rust_exceptions'](
    '#[expect(dead_code, reason = "allow(dead_code)")] fn probe() {}',
    'src/probe.rs', faults)
assert count == 1 and not faults, (count, faults)
faults = []
count = checker['rust_exceptions'](
    '#[expect(dead_code /* reason = "x" */)] fn probe() {}',
    'src/probe.rs', faults)
assert count == 1 and any('needs a reason' in fault for fault in faults), (count, faults)
"#,
    );
}

#[test]
fn checker_rejects_the_required_mutations() {
    // Given a valid copy, when each forbidden change is made, then checking fails.
    python_check(
        "import runpy; checker = runpy.run_path('tools/lint/check_lints.py'); \
         faults = checker['self_test'](); assert not faults, faults",
    );
}
