//! Static checks of the release workflows. They read `.github/` at run time and
//! pass with a message when that folder is absent (for example in the unpacked crate).

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("no .github/workflows folder here: check skipped");
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) == Some("yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).expect("read workflow")));
        }
    }
    out.sort();
    Some(out)
}

/// Split the text of a workflow into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent == 2 && line.trim_end().ends_with(':') && !line.trim_start().starts_with('#') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while i + 4 <= b.len() {
        if &b[i..i + 4] == b"LIB_"
            && (i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_'))
        {
            let mut j = i + 4;
            while j < b.len()
                && (b[j].is_ascii_uppercase() || b[j].is_ascii_digit() || b[j] == b'_')
            {
                j += 1;
            }
            used.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    used.sort();
    used.dedup();
    used.into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .collect()
}

#[test]
fn every_lib_name_is_defined() {
    let Some(files) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &files {
        for n in undefined_lib_names(text) {
            bad.push(format!("{file}: {n}"));
        }
    }
    assert!(bad.is_empty(), "undefined LIB_ names: {bad:?}");
}

#[test]
fn undefined_lib_name_is_found() {
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn tools_are_installed_before_use() {
    let Some(files) = workflows() else { return };
    let mut bad = Vec::new();
    for (file, text) in &files {
        for (job, body) in jobs(text) {
            if let Some(pos) = body.find("cpanm ") {
                let before = &body[..pos];
                let ok = before.contains("install -y cpanminus")
                    && before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"");
                if !ok {
                    bad.push(format!("{file}/{job}: cpanm not installed with PERL5LIB"));
                }
            }
            for line in body.lines() {
                if line.contains("-m pytest") || line.trim_start().starts_with("pytest ") {
                    let pos = body.find(line).unwrap();
                    let installed = body[..pos]
                        .lines()
                        .any(|l| l.contains("pip install") && l.contains("pytest"));
                    if !installed {
                        bad.push(format!("{file}/{job}: pytest not installed"));
                    }
                    break;
                }
            }
            let uses_java = body.lines().any(|l| {
                let t = l.trim_start();
                t.starts_with("javac ") || t.starts_with("java ") || t.starts_with("mvn ")
            });
            if uses_java {
                let pos = body.find("actions/setup-java@");
                let first = body.lines().position(|l| {
                    let t = l.trim_start();
                    t.starts_with("javac ") || t.starts_with("java ") || t.starts_with("mvn ")
                });
                let first_off: usize = body.lines().take(first.unwrap()).map(|l| l.len() + 1).sum();
                if pos.is_none_or(|p| p > first_off) {
                    bad.push(format!("{file}/{job}: no setup-java before Java use"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn no_machine_specific_java_home() {
    let Some(files) = workflows() else { return };
    for (file, text) in &files {
        if file == "maven.yml" {
            assert!(
                !text.contains("JAVA_HOME_"),
                "maven.yml names a machine JAVA_HOME"
            );
        }
    }
}

/// The `run:` text of the step named `name` in `text`.
fn step_run(text: &str, name: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.contains("- name:") && l.contains(name))
        .expect("step not found");
    let run = (start..lines.len())
        .find(|&i| lines[i].trim_start().starts_with("run: |"))
        .expect("run block not found");
    let indent = lines[run].len() - lines[run].trim_start().len();
    let mut out = String::new();
    for l in &lines[run + 1..] {
        let ind = l.len() - l.trim_start().len();
        if !l.trim().is_empty() && ind <= indent {
            break;
        }
        out.push_str(l.trim_start_matches(' '));
        out.push('\n');
    }
    out
}

fn run_tag_step(tag: &str, script: &str) -> bool {
    let tmp = std::env::temp_dir().join(format!("cpan-tag-{}-{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("dist")).unwrap();
    fs::write(tmp.join("dist/Math-RiceMath-Stats-v0.2.0.tar.gz"), "").unwrap();
    let env_file = tmp.join("env");
    fs::write(&env_file, "").unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&tmp)
        .env("TAG_REF", tag)
        .env("GITHUB_ENV", &env_file)
        .status()
        .is_ok_and(|s| s.success());
    let _ = fs::remove_dir_all(&tmp);
    ok
}

#[test]
fn cpan_tag_step_compares_versions() {
    let Some(files) = workflows() else { return };
    let (_, text) = files
        .iter()
        .find(|(n, _)| n == "cpan.yml")
        .expect("cpan.yml");
    let script = step_run(text, "Verify the tag matches the tarball version");
    assert!(run_tag_step("v0.2.0", &script));
    assert!(run_tag_step("perl-v0.2.0", &script));
    assert!(!run_tag_step("v0.2.1", &script));
}
