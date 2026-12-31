//! Given language gap files, checker writes preserve unrelated bytes and independent edits merge.

use core::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn Error>>;

/// Repository checks have no checker or contributor documents in the unpacked library crate.
fn repository_sources_present() -> bool {
    let present = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tools/check_language_functions.py")
        .is_file();
    if !present {
        println!("SKIPPED: repository gap checker is not shipped in the library crate");
    }
    present
}

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Result<Self, Box<dyn Error>> {
        let tree = Self(std::env::temp_dir().join(format!(
            "stats-language-parity-{}-{name}",
            std::process::id()
        )));
        for folder in ["tools", "capi/include", "go", "java", "docs"] {
            fs::create_dir_all(tree.0.join(folder))?;
        }
        fs::copy(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py"),
            tree.0.join("tools/check_language_functions.py"),
        )?;
        fs::write(
            tree.0.join("capi/include/stats.h"),
            "void rm_stats_mean(void);\nvoid rm_stats_median(void);\n",
        )?;
        fs::write(tree.0.join("go/stats.go"), "")?;
        fs::write(tree.0.join("java/Stats.java"), "")?;
        Ok(tree)
    }

    fn check(&self, args: &[&str]) -> Result<Output, Box<dyn Error>> {
        Ok(Command::new("python3")
            .args(["-I", "tools/check_language_functions.py"])
            .args(args)
            .current_dir(&self.0)
            .output()?)
    }

    fn git(&self, args: &[&str]) -> Result<String, Box<dyn Error>> {
        let output = Command::new("git")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .current_dir(&self.0)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()?;
        success(&output);
        Ok(String::from_utf8(output.stdout)?.trim().to_owned())
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn success(output: &Output) {
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn writes_only_changed_language_and_never_adds_gaps() -> TestResult {
    if !repository_sources_present() {
        return Ok(());
    }
    // Given two languages lacking the same functions, when initialized, then each has a file.
    let tree = Tree::new("isolation")?;
    success(&tree.check(&["--write"])?);
    let go = tree.0.join("tools/language_gaps/go.txt");
    let java = tree.0.join("tools/language_gaps/java.txt");
    let initial = fs::read(&go)?;
    assert_eq!(initial, fs::read(&java)?);
    assert_eq!(
        String::from_utf8(initial)?,
        "# Functions of the C header that this language does not have yet. Write them; add no line.\nmean\nmedian\n"
    );
    // Given a completed Go function, when checked, then the stale gap is reported.
    fs::write(tree.0.join("go/stats.go"), "func mean() {}")?;
    let stale = tree.check(&[])?;
    assert!(!stale.status.success());
    assert!(String::from_utf8_lossy(&stale.stderr).contains("go: mean is there: run --write"));
    // When repaired, then the other file retains its bytes and modification time.
    let java_before = fs::read(&java)?;
    let modified = fs::metadata(&java)?.modified()?;
    success(&tree.check(&["--write"])?);
    assert_eq!(java_before, fs::read(&java)?);
    assert_eq!(modified, fs::metadata(&java)?.modified()?);
    assert!(!fs::read_to_string(&go)?.lines().any(|line| line == "mean"));
    // Given a regression and a new language, when writing, then no gap is added.
    fs::write(tree.0.join("go/stats.go"), "")?;
    fs::create_dir(tree.0.join("perl"))?;
    let rejected = tree.check(&["--write"])?;
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("go: mean is absent"));
    assert!(!fs::read_to_string(&go)?.lines().any(|line| line == "mean"));
    assert!(!tree.0.join("tools/language_gaps/perl.txt").exists());
    // Given the last gap completed, when writing, then that language file is removed.
    fs::write(
        tree.0.join("go/stats.go"),
        "func mean() {}\nfunc median() {}",
    )?;
    fs::write(tree.0.join("perl/Stats.pm"), "sub mean {} sub median {}")?;
    success(&tree.check(&["--write"])?);
    assert!(!go.exists());
    assert_eq!(java_before, fs::read(&java)?);
    fs::write(tree.0.join("go/stats.go"), "func median() {}")?;
    let rejected = tree.check(&["--write"])?;
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("go: mean is absent"));
    assert!(!go.exists());
    Ok(())
}

#[test]
fn rejects_unknown_files_and_legacy_list() -> TestResult {
    if !repository_sources_present() {
        return Ok(());
    }
    let tree = Tree::new("validation")?;
    success(&tree.check(&["--write"])?);
    // Given an unknown file name, when checked or written, then validation fails.
    for name in ["unknown.txt", "go.csv"] {
        let path = tree.0.join("tools/language_gaps").join(name);
        fs::write(&path, "mean\n")?;
        for mode in [vec![], vec!["--write"]] {
            let output = tree.check(&mode)?;
            assert!(!output.status.success());
            assert!(String::from_utf8_lossy(&output.stderr).contains(name));
        }
        fs::remove_file(path)?;
    }
    // Given the legacy list, when checked or written, then both recovery commands are named.
    fs::write(tree.0.join("tools/language_gaps.txt"), "mean: go java\n")?;
    for mode in [vec![], vec!["--write"]] {
        let output = tree.check(&mode)?;
        assert!(!output.status.success());
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(
            message.contains("git rm tools/language_gaps.txt"),
            "{message}"
        );
        assert!(message.contains("python3 -I tools/check_language_functions.py --write"));
    }
    Ok(())
}

#[test]
fn independent_language_completions_merge_without_conflict() -> TestResult {
    if !repository_sources_present() {
        return Ok(());
    }
    if !Command::new("git")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        println!("SKIPPED: git is absent");
        return Ok(());
    }
    // Given two language files in a temporary repository, when each completion is committed
    // independently, then Git merges both removals without a conflict.
    let tree = Tree::new("merge")?;
    success(&tree.check(&["--write"])?);
    tree.git(&["init", "--quiet"])?;
    tree.git(&["add", "."])?;
    tree.git(&["commit", "--quiet", "-m", "Initial gaps"])?;
    let base = tree.git(&["rev-parse", "HEAD"])?;
    fs::write(tree.0.join("go/stats.go"), "func mean() {}")?;
    success(&tree.check(&["--write"])?);
    tree.git(&["add", "."])?;
    tree.git(&["commit", "--quiet", "-m", "Complete Go function"])?;
    let go_head = tree.git(&["rev-parse", "HEAD"])?;
    tree.git(&["checkout", "--quiet", "--detach", &base])?;
    fs::write(tree.0.join("java/Stats.java"), "void mean() {}")?;
    success(&tree.check(&["--write"])?);
    tree.git(&["add", "."])?;
    tree.git(&["commit", "--quiet", "-m", "Complete Java function"])?;
    tree.git(&["merge", "--quiet", "--no-edit", &go_head])?;
    success(&tree.check(&[])?);
    for language in ["go", "java"] {
        let gaps = fs::read_to_string(tree.0.join(format!("tools/language_gaps/{language}.txt")))?;
        assert!(!gaps.lines().any(|line| line == "mean"));
        assert!(gaps.lines().any(|line| line == "median"));
    }
    Ok(())
}

#[test]
fn contributor_instructions_explain_conflict_recovery() -> TestResult {
    if !repository_sources_present() {
        return Ok(());
    }
    // Given contributor guidance, when read, then both pages name the safe recovery command.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for name in ["AGENTS.md", "docs/language-coverage.md"] {
        let text = fs::read_to_string(root.join(name))?;
        for required in [
            "tools/language_gaps/LANGUAGE.txt",
            "python3 -I tools/check_language_functions.py --write",
            "take the version of the base",
            "`git rm`",
            "Never join both sides",
        ] {
            assert!(text.contains(required), "{name} lacks {required}");
        }
    }
    Ok(())
}
