//! Every package of the repository states the version of the crate.
//!
//! The files outside the published crate are read at run time; outside the repository
//! (no `tools/gate.sh`) the tests have nothing to check.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const VERSION: &str = env!("CARGO_PKG_VERSION");

type Outcome = Result<(), Box<dyn Error>>;

fn repository() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join("tools/gate.sh")
        .is_file()
        .then(|| root.to_path_buf())
}

// Given the head, when each manifest and CITATION.cff are read, then each states the version.
#[test]
fn every_package_states_the_crate_version() -> Outcome {
    let Some(root) = repository() else {
        return Ok(());
    };
    let toml = format!("\nversion = \"{VERSION}\"\n");
    let json = format!("\"version\": \"{VERSION}\"");
    for (file, line) in [
        ("capi/Cargo.toml", toml.clone()),
        ("wasm/Cargo.toml", toml.clone()),
        ("python/pyo3/Cargo.toml", toml.clone()),
        ("python/pyproject.toml", toml),
        ("CITATION.cff", format!("\nversion: {VERSION}\n")),
        ("wasm/js/package.json", json.clone()),
        ("excel/package.json", json),
        (
            "excel/manifest.xml",
            format!("<Version>{VERSION}.0</Version>"),
        ),
    ] {
        let text = fs::read_to_string(root.join(file))?;
        assert!(text.contains(&line), "{file} does not state {VERSION}");
    }
    Ok(())
}

// Given the head, when every Cargo.lock is read, then our own packages state the version.
#[test]
fn lock_files_state_the_crate_version() -> Outcome {
    let Some(root) = repository() else {
        return Ok(());
    };
    for (file, names) in [
        (
            "Cargo.lock",
            &[
                "ricemath-descriptive-stats",
                "ricemath-descriptive-stats-capi",
                "ricemath-descriptive-stats-wasm",
            ][..],
        ),
        (
            "python/pyo3/Cargo.lock",
            &["pyrmathstats-pyo3", "ricemath-descriptive-stats"][..],
        ),
    ] {
        let text = fs::read_to_string(root.join(file))?;
        for name in names {
            let entry = format!("name = \"{name}\"\nversion = \"{VERSION}\"\n");
            assert!(text.contains(&entry), "{file}: {name} is not {VERSION}");
        }
    }
    Ok(())
}

// Given a pyproject.toml with another version, when the gate check runs, then it fails.
#[test]
fn gate_check_fails_on_a_different_python_version() -> Outcome {
    let Some(root) = repository() else {
        return Ok(());
    };
    let gate = fs::read_to_string(root.join("tools/gate.sh"))?;
    assert!(gate.contains("\npython3 -I tools/check_versions.py\n"));
    if Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg("pass")
        .output()
        .is_err()
    {
        println!("SKIP gate_check_fails_on_a_different_python_version: python3 cannot start");
        return Ok(());
    }

    let tree = Path::new(env!("CARGO_TARGET_TMPDIR")).join("version_tree");
    fs::create_dir_all(tree.join("python"))?;
    fs::write(tree.join("Cargo.toml"), "[package]\nversion = \"1.2.3\"\n")?;
    for (python, passes) in [("1.2.3", true), ("1.2.4", false)] {
        let text = format!("[project]\nversion = \"{python}\"\n");
        fs::write(tree.join("python/pyproject.toml"), text)?;
        let status = Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/check_versions.py"))
            .arg(&tree)
            .status()?;
        assert_eq!(status.success(), passes, "pyproject version {python}");
    }
    Ok(())
}
