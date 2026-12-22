//! Given lint-standard inputs, the checker accepts reasons and rejects hidden suppressions.

use std::process::Command;

/// Run python3 on `args`. None, after a SKIP line, when python3 cannot start.
fn python_check(args: &[&str]) -> Option<String> {
    let Ok(output) = Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        println!("SKIP lint_standard: python3 cannot start");
        return None;
    };
    assert!(
        output.status.success(),
        "checker failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Some(String::from_utf8(output.stdout).expect("checker output is UTF-8"))
}

fn inspect_attribute(source: &str) -> Option<String> {
    python_check(&[
        "-c",
        "import runpy, sys; checker = runpy.run_path('tools/lint/check_lints.py'); \
         faults = []; count = checker['rust_exceptions'](sys.argv[1], 'src/probe.rs', faults); \
         print(count); print('\\n'.join(faults), end='')",
        source,
    ])
}

#[test]
fn reason_text_is_data_and_comments_do_not_supply_reasons() {
    // Given lint-like reason text, when parsed, then only real attributes count.
    // The probe source is split with concat! so this file holds no literal attribute text.
    let Some(first) = inspect_attribute(concat!(
        "#[",
        r#"expect(dead_code, reason = "allow(dead_code)")] fn probe() {}"#
    )) else {
        return;
    };
    assert_eq!(first, "1\n");
    assert_eq!(
        inspect_attribute(concat!(
            "#[",
            r#"expect(dead_code /* reason = "x" */)] fn probe() {}"#
        ))
        .as_deref(),
        Some("1\ncheck_lints: src/probe.rs: expect attribute needs a reason string")
    );
}

#[test]
fn checker_rejects_the_required_mutations() {
    // Given a valid copy, when each forbidden change is made, then checking fails.
    let Some(output) = python_check(&["tools/lint/check_lints.py", "--self-test"]) else {
        return;
    };
    assert!(output.starts_with("lint standard v1: ok, "), "{output}");
}
