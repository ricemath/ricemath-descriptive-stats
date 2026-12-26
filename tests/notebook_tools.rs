//! The first-steps notebook: the generator gives the same bytes twice, the stored
//! outputs agree with the package, and a changed stored number fails and names its cell.
//! The tools run as python3 with the package on the path and the C library of capi/.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ricemath-notebook-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("scratch directory");
    dir.join(name)
}

fn run_tool(args: &[&str]) -> Output {
    let lib = std::env::var("RICEMATH_STATS_LIB").unwrap_or_else(|_| {
        root()
            .join("target/release/libricemath_descriptive_stats_capi.so")
            .display()
            .to_string()
    });
    Command::new("python3")
        .args(args)
        .current_dir(root())
        .env("PYTHONPATH", "python")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_STATS_LIB", lib)
        .output()
        .expect("python3 runs")
}

#[test]
fn generator_gives_the_same_bytes_twice() {
    let first = scratch("first.ipynb");
    let second = scratch("second.ipynb");
    let a = run_tool(&["tools/gen_notebook.py", "--out", first.to_str().unwrap()]);
    let b = run_tool(&["tools/gen_notebook.py", "--out", second.to_str().unwrap()]);
    assert!(a.status.success(), "{}", String::from_utf8_lossy(&a.stderr));
    assert!(b.status.success(), "{}", String::from_utf8_lossy(&b.stderr));
    assert_eq!(fs::read(&first).unwrap(), fs::read(&second).unwrap());
}

#[test]
fn committed_notebook_is_current_and_its_outputs_agree() {
    let stale = run_tool(&["tools/gen_notebook.py", "--check"]);
    assert!(
        stale.status.success(),
        "{}",
        String::from_utf8_lossy(&stale.stderr)
    );
    let check = run_tool(&["tools/check_notebook.py"]);
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    assert!(String::from_utf8_lossy(&check.stdout).contains("agree"));
}

#[test]
fn check_is_green_when_matplotlib_is_importable() {
    // A false matplotlib package on the path: the stored text must not depend on it.
    let dir = scratch("fake-matplotlib");
    let package = dir.parent().unwrap().join("fake-matplotlib-pkg");
    fs::create_dir_all(package.join("matplotlib")).unwrap();
    fs::write(package.join("matplotlib/__init__.py"), "").unwrap();
    let lib = std::env::var("RICEMATH_STATS_LIB").unwrap_or_else(|_| {
        root()
            .join("target/release/libricemath_descriptive_stats_capi.so")
            .display()
            .to_string()
    });
    let path = format!("python:{}", package.display());
    let check = Command::new("python3")
        .args(["tools/gen_notebook.py", "--check"])
        .current_dir(root())
        .env("PYTHONPATH", path)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("RICEMATH_STATS_LIB", lib)
        .output()
        .expect("python3 runs");
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
}

#[test]
fn changed_stored_number_fails_and_names_the_cell() {
    let text = fs::read_to_string(root().join("notebooks/first_steps.ipynb")).unwrap();
    let changed = text.replacen(r"mean 5.0 U\n", r"mean 5.5 U\n", 1);
    assert_ne!(changed, text, "the stored mean output is in the notebook");
    let path = scratch("changed.ipynb");
    fs::write(&path, changed).unwrap();
    let check = run_tool(&["tools/check_notebook.py", path.to_str().unwrap()]);
    assert!(!check.status.success());
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(stderr.contains("cell 4 differs"), "{stderr}");
}
