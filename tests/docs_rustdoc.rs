//! Checks guidance for public functions, including trait methods and batch calls.

use std::fs;
use std::path::Path;

fn inspect(path: &Path) -> usize {
    let source = fs::read_to_string(path).expect("source");
    let mut docs = String::new();
    let mut count = 0;
    let mut float_trait = false;
    for line in source.lines() {
        let line = line.trim();
        if line.starts_with("pub trait Float:") {
            float_trait = true;
        }
        if line == "}" {
            float_trait = false;
        }
        if let Some(doc) = line.strip_prefix("///") {
            docs.push_str(doc.trim_start());
            docs.push('\n');
            continue;
        }
        let function = line.starts_with("pub fn ")
            || line.starts_with("pub const fn ")
            || (float_trait && line.starts_with("fn "));
        if function {
            count += 1;
            let first = docs.split("\n\n").next().unwrap_or_default();
            assert!(first.contains("Use "), "{}: {line}: usage", path.display());
            let related = docs
                .split("# See also")
                .nth(1)
                .or_else(|| docs.split("# How it fits").nth(1))
                .unwrap_or_else(|| panic!("{}: {line}: related guidance", path.display()));
            assert!(
                related.contains("[`"),
                "{}: {line}: intra-doc link",
                path.display()
            );
            assert!(
                related.contains("https://en.wikipedia.org/wiki/"),
                "{}: {line}: reading link",
                path.display()
            );
        }
        if !line.starts_with("#[") {
            docs.clear();
        }
    }
    count
}

#[test]
fn public_function_guidance() {
    let mut count = 0;
    for entry in fs::read_dir("src").expect("source directory") {
        let path = entry.expect("source entry").path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            count += inspect(&path);
        }
    }
    count += inspect(Path::new("src/batch/kernel.rs"));
    assert_eq!(count, 58, "complete public function inventory");
}
