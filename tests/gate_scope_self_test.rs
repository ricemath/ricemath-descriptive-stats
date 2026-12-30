//! Runs the self-test of `tools/gate_scope.py`: the rules that leave out the gate steps of the
//! languages that a review does not touch. The crate package has no tools/ folder, so the test
//! passes with a message when python3 or the file is not there.

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let python = match Command::new("python3").arg("--version").output() {
        Ok(out) if out.status.success() => "python3",
        _ => {
            eprintln!("gate_scope self-test skipped: python3 is not installed");
            return;
        }
    };
    let out = Command::new(python)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .output()
        .expect("python3 starts");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "gate_scope self-test failed:\n{text}");
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output:\n{text}"
    );
}
