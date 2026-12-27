//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its
//! full path needs only the short name. Uses `readelf -d` and `cc`.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_descriptive_stats_capi.so";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Builds the library now (cargo test does not build a cdylib), then returns its path, or an
/// empty path when the build or the file is missing. An old file in target/ is never used.
fn find_library() -> PathBuf {
    let built = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", env!("CARGO_PKG_NAME")])
        .current_dir(root())
        .status()
        .is_ok_and(|s| s.success());
    if !built {
        return PathBuf::new();
    }
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => root().join("target"),
    };
    let path = target.join("debug").join(SHORT);
    if path.exists() { path } else { PathBuf::new() }
}

fn readelf(path: &Path) -> String {
    Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default()
}

fn needed_names(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| {
            let start = l.find('[')?;
            let end = l.rfind(']')?;
            Some(l[start + 1..end].to_string())
        })
        .collect()
}

#[test]
fn soname_is_short_name() {
    // Given a Linux build of the library, when it is read, then its SONAME is lib<name>.so.
    let lib = find_library();
    assert!(
        !lib.as_os_str().is_empty(),
        "{SHORT} not built; run cargo build -p ricemath-descriptive-stats-capi"
    );
    let soname = readelf(&lib)
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| {
            l.find('[')
                .map(|i| l[i + 1..].trim_end_matches(']').to_string())
        })
        .unwrap_or_default();
    assert_eq!(soname, SHORT);
}

#[test]
fn program_linked_by_full_path_needs_short_name() {
    // Given a program linked with the full path of the library, when its NEEDED list is read,
    // then it names only lib<name>.so and no folder.
    let lib = find_library();
    assert!(
        !lib.as_os_str().is_empty(),
        "{SHORT} not built; run cargo build -p ricemath-descriptive-stats-capi"
    );
    let exe = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-smoke");
    let linked = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/tests/smoke.c"))
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .is_ok_and(|s| s.success());
    assert!(linked, "link by full path failed");
    let needed = needed_names(&readelf(&exe));
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a folder: {needed:?}"
    );
}
