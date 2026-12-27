//! Each step of `.github/workflows/wheels.yml` that runs `maturin build` stages the licence files of the
//! repository root first (`tools/python/stage_licences.sh`), and each job that uploads wheels checks them
//! (`tools/python/check_wheel_licences.py`) before the upload. The test reads the workflow text and refuses
//! a changed copy: a step without the call, or a job whose check comes after the upload.

use core::error::Error;
use std::fs;
use std::path::Path;

type TestResult = Result<(), Box<dyn Error>>;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";

fn workflow() -> std::io::Result<String> {
    fs::read_to_string(Path::new(ROOT).join(".github/workflows/wheels.yml"))
}

/// The jobs of a workflow: each job name at two spaces of indent, with the text of the job.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        let is_job = line.len() > 3
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// The steps of a job: each step starts with `      - ` at six spaces of indent.
fn steps(job: &str) -> Vec<&str> {
    job.split("\n      - ").skip(1).collect()
}

/// Checks the staging and the wheel checks of every job. The first problem found is the error.
fn check_workflow(text: &str) -> Result<(), String> {
    for (job, body) in jobs(text) {
        let mut checked = false;
        for step in steps(&body) {
            if let Some(build) = step.find("maturin build") {
                match step.find(STAGE) {
                    Some(stage) if stage < build => {}
                    _ => {
                        return Err(format!(
                            "{job}: a step runs maturin build without {STAGE} first"
                        ));
                    }
                }
            }
            if step.contains(CHECK) {
                checked = true;
            }
            if step.contains("upload-artifact") && step.contains("wheelhouse/*.whl") && !checked {
                return Err(format!(
                    "{job}: the wheels are uploaded before {CHECK} checks them"
                ));
            }
        }
    }
    Ok(())
}

#[test]
fn the_workflow_stages_and_checks_the_licence_files() -> TestResult {
    let text = workflow()?;
    if let Err(problem) = check_workflow(&text) {
        return Err(problem.into());
    }
    // Three builds (Linux image, macOS and Windows, free-threaded) each stage the files.
    assert_eq!(
        text.matches("maturin build").count(),
        3,
        "the number of maturin build steps changed"
    );
    assert_eq!(
        text.matches(STAGE).count(),
        3,
        "each maturin build step stages the licence files"
    );
    assert_eq!(
        text.matches(CHECK).count(),
        3,
        "each wheel job checks its wheels"
    );
    Ok(())
}

#[test]
fn a_step_without_the_staging_is_refused() -> TestResult {
    let text = workflow()?.replace(STAGE, "true");
    let problem = check_workflow(&text)
        .err()
        .ok_or("a step without the staging passed")?;
    assert!(problem.contains("without"), "{problem}");
    Ok(())
}

#[test]
fn a_job_without_the_wheel_check_is_refused() -> TestResult {
    let text = workflow()?.replace(CHECK, "tools/python/removed.py");
    let problem = check_workflow(&text)
        .err()
        .ok_or("a job without the check passed")?;
    assert!(problem.contains("before"), "{problem}");
    Ok(())
}

#[test]
fn a_check_placed_after_the_upload_is_refused() -> TestResult {
    let text = workflow()?;
    // Move the Linux check after its upload: the job uploads before it checks.
    let check_step = "      - name: Check the wheel licences\n        if: matrix.image != ''\n        shell: bash\n        run: python3 -I tools/python/check_wheel_licences.py wheelhouse\n";
    let upload = "      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2\n        with:\n          name: wheels-${{ matrix.name }}\n          path: wheelhouse/*.whl\n";
    assert!(
        text.contains(check_step),
        "the Linux check step is not in the workflow"
    );
    assert!(
        text.contains(upload),
        "the Linux upload step is not in the workflow"
    );
    let other_check = "      - name: Check the wheel licences\n        if: matrix.image == ''\n        shell: bash\n        run: python -I tools/python/check_wheel_licences.py wheelhouse\n";
    assert!(
        text.contains(other_check),
        "the macOS and Windows check step is not in the workflow"
    );
    // Move both checks of the wheels job to just after its upload: the upload then comes first.
    let moved = text
        .replacen(check_step, "", 1)
        .replacen(other_check, "", 1)
        .replacen(upload, &format!("{upload}{check_step}{other_check}"), 1);
    let problem = check_workflow(&moved)
        .err()
        .ok_or("a check after the upload passed")?;
    assert!(problem.contains("uploaded before"), "{problem}");
    Ok(())
}

#[test]
fn a_changed_copy_of_the_workflow_is_refused() -> TestResult {
    let text = workflow()?;
    // The macOS and Windows step without its staging call.
    let unstaged = text.replacen(
        "          bash tools/python/stage_licences.sh\n          cd python\n          python -m maturin build",
        "          cd python\n          python -m maturin build",
        1,
    );
    assert_ne!(unstaged, text, "the copy was not changed");
    let problem = check_workflow(&unstaged)
        .err()
        .ok_or("a copy without the staging passed")?;
    assert!(problem.contains("without"), "{problem}");
    // The free-threaded step with its staging call after the build.
    let late = text.replacen(
        "          bash tools/python/stage_licences.sh\n          (cd python && python -m maturin build",
        "          (cd python && python -m maturin build",
        1,
    );
    assert_ne!(late, text, "the late copy was not changed");
    let late = format!("{late}");
    let late = late.replacen(
        "          (cd python && python -m maturin build --release --locked --no-default-features --features free-threaded -i python --out ../wheelhouse)\n",
        "          (cd python && python -m maturin build --release --locked --no-default-features --features free-threaded -i python --out ../wheelhouse)\n          bash tools/python/stage_licences.sh\n",
        1,
    );
    let problem = check_workflow(&late)
        .err()
        .ok_or("a copy that stages after the build passed")?;
    assert!(problem.contains("without"), "{problem}");
    Ok(())
}
