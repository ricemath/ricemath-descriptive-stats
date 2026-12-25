//! Given the C page docs/c-api.md, each example is compiled and run, and its output equals the block on the page.
#![cfg(test)]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../../tests/tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

type Check<T> = Result<T, String>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn page() -> Check<String> {
    fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())
}

/// Fenced blocks as (language, text) pairs; `indent` is the number of spaces before each fence.
fn fences(text: &str, indent: usize) -> Vec<(String, String)> {
    let pad = " ".repeat(indent);
    let mut found = Vec::new();
    let mut open: Option<(String, Vec<String>)> = None;
    for line in text.lines() {
        match open.take() {
            None => {
                if let Some(lang) = line.strip_prefix(&format!("{pad}```")) {
                    open = Some((lang.to_string(), Vec::new()));
                }
            }
            Some((lang, mut body)) => {
                if line == format!("{pad}```") {
                    found.push((lang, body.join("\n")));
                } else {
                    body.push(line.strip_prefix(&pad).unwrap_or(line).to_string());
                    open = Some((lang, body));
                }
            }
        }
    }
    found
}

/// Pairs of a C block and the text block that follows it.
fn pairs(text: &str, indent: usize) -> Vec<(String, String)> {
    let blocks = fences(text, indent);
    let mut out = Vec::new();
    for (i, (lang, code)) in blocks.iter().enumerate() {
        if lang == "c" {
            if let Some((next, shown)) = blocks.get(i + 1) {
                if next == "text" {
                    out.push((code.clone(), shown.clone()));
                }
            }
        }
    }
    out
}

#[cfg(all(unix, not(target_env = "musl")))]
fn build_library() -> Check<PathBuf> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(root())
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-descriptive-stats-capi",
        ])
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("cargo build of the C library failed".into());
    }
    let target =
        std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    Ok(target.join("release/libricemath_descriptive_stats_capi.a"))
}

#[cfg(all(unix, not(target_env = "musl")))]
fn run_c(name: &str, source: &str) -> Check<String> {
    let library = build_library()?;
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let c_file = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    fs::write(&c_file, source).map_err(|e| e.to_string())?;
    let compiled = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c_file)
        .arg(&library)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !compiled.status.success() {
        return Err(String::from_utf8_lossy(&compiled.stderr).into_owned());
    }
    let ran = Command::new(&exe).output().map_err(|e| e.to_string())?;
    if !ran.status.success() {
        return Err(format!("{name} exited with {}", ran.status));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

fn section<'a>(text: &'a str, from: &str, to: &str) -> Check<&'a str> {
    let start = text.split(from).nth(1).ok_or(format!("no {from}"))?;
    start.split(to).next().ok_or(format!("no {to}"))
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn quick_start_programs_print_the_output_on_the_page() -> Check<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let text = page()?;
    let start = section(&text, "\n## Quick start\n", "\n### A larger program\n")?;
    let programs = pairs(start, 0);
    assert_eq!(
        programs.len(),
        2,
        "the quick start has a result program and an error program"
    );
    for (i, (code, shown)) in programs.iter().enumerate() {
        assert!(
            code.contains("int main"),
            "a quick start block is a complete program"
        );
        let got = run_c(&format!("quick_start_{i}"), code)?;
        assert_eq!(got.trim_end(), shown.trim_end(), "quick start program {i}");
    }
    Ok(())
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn every_function_example_prints_the_output_on_the_page() -> Check<()> {
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    let text = page()?;
    let functions = section(&text, "\n## Functions\n", "\n## Errors\n")?;
    let mut examples = Vec::new();
    for part in functions.split("\n### `").skip(1) {
        let name = part.split('`').next().unwrap_or_default().to_string();
        let found = pairs(part, 2);
        assert_eq!(
            found.len(),
            1,
            "{name} needs one C example and one output block"
        );
        examples.push((name, found[0].0.clone(), found[0].1.clone()));
    }
    assert_eq!(examples.len(), 36, "each of the 36 functions has a section");
    let mut program = String::from(
        "#include \"ricemath_descriptive_stats.h\"\n#include <stdio.h>\n\nint main(void)\n{\n",
    );
    for (i, (_, code, _)) in examples.iter().enumerate() {
        program.push_str("    printf(\"@@");
        program.push_str(&i.to_string());
        program.push_str("\\n\");\n    {\n");
        for line in code.lines() {
            program.push_str("        ");
            program.push_str(line);
            program.push('\n');
        }
        program.push_str("    }\n");
    }
    program.push_str("    return 0;\n}\n");
    let got = run_c("function_examples", &program)?;
    let mut outputs: Vec<String> = Vec::new();
    for line in got.lines() {
        if line.starts_with("@@") {
            outputs.push(String::new());
        } else if let Some(last) = outputs.last_mut() {
            if !last.is_empty() {
                last.push('\n');
            }
            last.push_str(line);
        }
    }
    assert_eq!(outputs.len(), examples.len());
    for ((name, _, shown), actual) in examples.iter().zip(&outputs) {
        assert_eq!(actual.trim_end(), shown.trim_end(), "example of {name}");
    }
    Ok(())
}

#[test]
fn page_has_the_required_sections_in_order() -> Check<()> {
    let text = page()?;
    let mut headings = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && (line.starts_with("# ") || line.starts_with("## ")) {
            headings.push(line);
        }
    }
    assert_eq!(
        headings,
        [
            "# ricemath-descriptive-stats, for C",
            "## Install",
            "## Prebuilt archives",
            "## Quick start",
            "## Functions",
            "## Errors",
            "## Number types",
            "## Accuracy",
            "## Release notes",
            "## Help",
            "## Technical notes",
        ]
    );
    Ok(())
}
