//! Checks the fixed author and maintainer fields of the Ada package (ada/alire.toml).
//! When the ada/ folder is absent (for example in the unpacked crate file) the test prints a message and passes.

use std::fs;
use std::path::PathBuf;

const AUTHORS: &str = "authors = [\"Kevin J. Rice\"]";
const MAINTAINERS: &str = "maintainers = [\"Kevin J. Rice <info@ricemath.com>\"]";

#[test]
fn ada_alire_author_fields_are_fixed() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("ada");
    if !dir.is_dir() {
        println!("ada/ folder not present; skipping ada package data check");
        return;
    }
    let text = fs::read_to_string(dir.join("alire.toml")).expect("ada/alire.toml is readable");
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    assert!(
        lines.contains(&AUTHORS),
        "ada/alire.toml must contain exactly: {AUTHORS}"
    );
    assert!(
        lines.contains(&MAINTAINERS),
        "ada/alire.toml must contain exactly: {MAINTAINERS}"
    );
    assert_eq!(
        lines.iter().filter(|l| l.starts_with("authors")).count(),
        1,
        "exactly one authors line"
    );
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.starts_with("maintainers ="))
            .count(),
        1,
        "exactly one maintainers line"
    );
}
