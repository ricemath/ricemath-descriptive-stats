//! Text check of `.github/workflows/c-release.yml`: the name check and the relocated run are present.

use std::fs;
use std::path::PathBuf;

fn workflow() -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml");
    fs::read_to_string(p).unwrap_or_default()
}

#[test]
fn workflow_checks_names_and_runs_relocated_library() {
    // Given the release workflow, when it is read, then it checks the install name or SONAME
    // and runs the library from a folder with no build folder.
    let w = workflow();
    assert!(!w.is_empty(), "c-release.yml not readable");
    for needle in [
        "Check the name of the staged shared library",
        "otool -D",
        "readelf -d",
        "Library soname:",
        "Run the staged library from a folder with no build folder",
        "moved-release-",
        "-Wl,-rpath,\"$relocated/lib\"",
    ] {
        assert!(w.contains(needle), "workflow lacks {needle}");
    }
}
