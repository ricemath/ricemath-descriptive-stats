//! Checks that each test file of capi/tests/ runs in a platform job of release-ci.yml or is named as an
//! exception there (a line "capi test exception: <file stem> -- <reason>").

use std::fs;
use std::path::PathBuf;

const WORKFLOW: &str = ".github/workflows/release-ci.yml";
const JOBS: [&str; 3] = ["native", "musl", "emulated"];

fn repo_file(rel: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).expect("repository file is readable")
}

fn test_stems() -> Vec<String> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("capi/tests");
    let mut stems: Vec<String> = fs::read_dir(dir)
        .expect("capi/tests is readable")
        .filter_map(|e| {
            let path = e.ok()?.path();
            (path.extension()? == "rs")
                .then(|| path.file_stem()?.to_str().map(str::to_string))
                .flatten()
        })
        .collect();
    stems.sort();
    stems
}

/// The text of one job: from its key to the next job key at the same indent.
fn job_text<'a>(wf: &'a str, name: &str) -> &'a str {
    let Some(start) = wf.find(&format!("\n  {name}:\n")) else {
        return "";
    };
    let rest = &wf[start + 1..];
    let end = rest
        .match_indices("\n  ")
        .map(|(at, _)| at)
        .find(|&at| rest[at + 3..].starts_with(|c: char| c != ' ' && c != '\n'))
        .unwrap_or(rest.len());
    &rest[..end]
}

fn exceptions(wf: &str) -> Vec<String> {
    wf.lines()
        .filter_map(|l| l.split_once("capi test exception:").map(|(_, rest)| rest))
        .filter_map(|rest| rest.split_whitespace().next().map(str::to_string))
        .collect()
}

/// True when the job runs `cargo test` or `cross test` for the whole C package (no `--test` list).
fn runs_whole_package(job: &str) -> bool {
    job.lines().any(|l| {
        (l.contains("cargo test") || l.contains("cross test"))
            && l.contains("-p \"$LIB_CAPI_PACKAGE\"")
            && !l.contains("--test")
    })
}

/// True when the job names the test file with `--test <stem>`.
fn names_test(job: &str, stem: &str) -> bool {
    let tokens: Vec<&str> = job.split_whitespace().collect();
    tokens.windows(2).any(|w| w[0] == "--test" && w[1] == stem)
}

/// An exception that names no file of capi/tests/ is stale.
fn stale_exceptions(stems: &[String], wf: &str) -> Result<(), String> {
    match exceptions(wf)
        .into_iter()
        .find(|name| !stems.contains(name))
    {
        Some(name) => Err(format!("exception names no test file: {name}")),
        None => Ok(()),
    }
}

fn check(stems: &[String], wf: &str) -> Result<(), String> {
    let excepted = exceptions(wf);
    for stem in stems {
        if excepted.contains(stem) {
            continue;
        }
        let covered = JOBS
            .iter()
            .map(|j| job_text(wf, j))
            .any(|job| runs_whole_package(job) || names_test(job, stem));
        if !covered {
            return Err(format!(
                "capi/tests/{stem}.rs runs in no platform job and is not an exception"
            ));
        }
    }
    Ok(())
}

#[test]
fn every_capi_test_file_runs_in_a_job_or_is_an_exception() {
    let wf = repo_file(WORKFLOW);
    if let Err(e) = stale_exceptions(&test_stems(), &wf).and(check(&test_stems(), &wf)) {
        panic!("{e}");
    }
}

/// The workflow before the change: native and musl named nine files of capi/tests/ and emulated ran
/// no C package test. With the whole-package command gone, a file that is not named is in no job.
fn old_named_lists_workflow() -> String {
    let wf = repo_file(WORKFLOW);
    let new_native = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n";
    let old_list = "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test count_tests \
        --test mutants_1_text --test ratio_of_means --test regression_histogram --test replay \
        --test running_quantiles --test sample_tests_limits --test stats_tests_replay --test streaming\n";
    let emulated_at = wf
        .find("      - name: Test all tests of the C package")
        .expect("emulated C package step present");
    wf[..emulated_at].replace(new_native, old_list)
}

#[test]
fn a_new_test_file_in_neither_place_fails() {
    let stems = vec!["brand_new_check".to_string()];
    let err = check(&stems, &old_named_lists_workflow()).expect_err("new file must fail");
    assert!(err.contains("brand_new_check"), "{err}");
}

#[test]
fn the_old_named_list_leaves_files_out() {
    let err = check(&test_stems(), &old_named_lists_workflow()).expect_err("old lists must fail");
    assert!(
        err.contains("c_release_workflow") || err.contains("whole_task"),
        "{err}"
    );
}

#[test]
fn an_exception_for_a_missing_file_fails() {
    let wf = repo_file(WORKFLOW).replace(
        "capi test exception: page_examples",
        "capi test exception: no_such_file",
    );
    assert!(stale_exceptions(&test_stems(), &wf).is_err());
}
