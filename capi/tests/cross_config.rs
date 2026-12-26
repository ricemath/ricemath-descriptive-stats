//! Checks the cross settings and the emulated job of release-ci.yml.
// Checks that the emulated job of release-ci.yml uses .github/cross.toml, and that
// the s390x and powerpc64le targets keep runner = "native" (QEMU 5.1.0 fault).
use std::fs;
use std::path::PathBuf;

fn repo_file(rel: &str) -> std::io::Result<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(rel))
}

// Returns the lines of the table [target.<name>] up to the next table header.
fn table_body(toml: &str, target: &str) -> Option<Vec<String>> {
    let header = format!("[target.{target}]");
    let mut lines = toml.lines();
    lines.find(|l| l.trim() == header)?;
    let mut body = Vec::new();
    for line in lines {
        let t = line.trim();
        if t.starts_with('[') {
            break;
        }
        if !t.is_empty() && !t.starts_with('#') {
            body.push(t.to_string());
        }
    }
    Some(body)
}

const JOB_TARGETS: [&str; 5] = [
    "i686-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "s390x-unknown-linux-gnu",
    "riscv64gc-unknown-linux-gnu",
    "powerpc64le-unknown-linux-gnu",
];

#[test]
fn every_emulated_target_has_a_table_in_cross_toml() {
    let toml = repo_file(".github/cross.toml").expect("repository file is readable");
    for t in JOB_TARGETS {
        assert!(table_body(&toml, t).is_some(), "missing [target.{t}]");
    }
}

#[test]
fn s390x_and_powerpc64le_run_native_under_the_runner_qemu() {
    let toml = repo_file(".github/cross.toml").expect("repository file is readable");
    for t in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let body = table_body(&toml, t).expect("table present");
        assert!(
            body.iter().any(|l| l == r#"runner = "native""#),
            "[target.{t}] lost runner = \"native\""
        );
    }
}

#[test]
fn emulated_job_points_cross_at_the_config_after_installing_qemu() {
    let wf = repo_file(".github/workflows/release-ci.yml").expect("repository file is readable");
    let job_start = wf.find("\n  emulated:").expect("emulated job present");
    let job = &wf[job_start..];
    let install = job
        .find("Install QEMU handlers and cross")
        .expect("QEMU install step present");
    let config = job.find("CROSS_CONFIG=").expect("job sets CROSS_CONFIG");
    let cross = job.find("cross test").expect("job runs cross test");
    assert!(
        install < config && config < cross,
        "order: install, CROSS_CONFIG, cross test"
    );
    assert!(
        job.contains("$GITHUB_WORKSPACE/.github/cross.toml"),
        "CROSS_CONFIG must point at the full path of .github/cross.toml"
    );
}
