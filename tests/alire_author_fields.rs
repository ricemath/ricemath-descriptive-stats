//! Checks the author and maintainer fields of the Ada package file.
//!
//! The file is read at run time: the gate also runs tests from an unpacked
//! crate, where the ada/ folder does not exist. In that case the test passes
//! with a message.

use std::path::Path;

fn read_alire() -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let ada = root.join("ada");
    if !ada.is_dir() {
        eprintln!("ada/ folder not present in this copy; skipping alire author check");
        return None;
    }
    let path = ada.join("alire.toml");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("ada/alire.toml must exist and be readable: {e}"));
    Some(text)
}

fn toml_lines(text: &str) -> Vec<String> {
    text.lines().map(|l| l.trim().to_string()).collect()
}

#[test]
fn alire_authors_field_is_exact() {
    let Some(text) = read_alire() else { return };
    let lines = toml_lines(&text);
    let count = lines
        .iter()
        .filter(|l| l.starts_with("authors"))
        .count();
    assert_eq!(count, 1, "ada/alire.toml must have exactly one authors key");
    assert!(
        lines.iter().any(|l| l == r#"authors = ["Kevin J. Rice"]"#),
        "ada/alire.toml authors must be exactly [\"Kevin J. Rice\"]"
    );
}

#[test]
fn alire_maintainers_field_is_exact() {
    let Some(text) = read_alire() else { return };
    let lines = toml_lines(&text);
    let count = lines
        .iter()
        .filter(|l| l.starts_with("maintainers ") || l.starts_with("maintainers="))
        .count();
    assert_eq!(count, 1, "ada/alire.toml must have exactly one maintainers key");
    assert!(
        lines
            .iter()
            .any(|l| l == r#"maintainers = ["Kevin J. Rice <info@ricemath.com>"]"#),
        "ada/alire.toml maintainers must be exactly [\"Kevin J. Rice <info@ricemath.com>\"]"
    );
}
