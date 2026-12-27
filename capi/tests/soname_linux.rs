//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its
//! full path needs only the short name. Uses `readelf -d` and `cc`.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_descriptive_stats_capi.so";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn find_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("target"));
    for profile in ["debug", "release"] {
        let p = target.join(profile).join(SHORT);
        if p.exists() {
            return p;
        }
    }
    panic!("shared library {SHORT} not built; run cargo build -p ricemath-descriptive-stats-capi");
}

fn readelf(path: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf must run");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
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
    let dynamic = readelf(&lib);
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.find('[').map(|i| l[i + 1..].trim_end_matches(']').to_string()))
        .expect("the library has no SONAME");
    assert_eq!(soname, SHORT);
}

#[test]
fn program_linked_by_full_path_needs_short_name() {
    // Given a program linked with the full path of the library, when its NEEDED list is read,
    // then it names only lib<name>.so and no folder.
    let lib = find_library();
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let exe = out_dir.join("soname-smoke");
    let smoke = root().join("capi/tests/smoke.c");
    let include = root().join("capi/include");
    let status = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(&include)
        .arg(&smoke)
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .expect("cc must run");
    assert!(status.success(), "link by full path failed");
    let needed = needed_names(&readelf(&exe));
    assert!(needed.iter().any(|n| n == SHORT), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a folder: {needed:?}"
    );
}
