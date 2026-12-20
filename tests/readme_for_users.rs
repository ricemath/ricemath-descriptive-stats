//! Checks that README.md, the crates.io page, is written for Rust users.

const README: &str = include_str!("../README.md");

/// Gives the byte offset of a heading line, or `None` when it is absent.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

// Given README.md, when its first line is read, then it is the crate name heading.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-descriptive-stats"));
}

// Given README.md, when its start is read, then the Languages line and a plain description come
// before Install.
#[test]
fn languages_and_description_precede_install() {
    let mut lines = README
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty());
    let first = lines.next().unwrap_or_default();
    assert!(first.starts_with("**Languages:** [Rust]("), "{first}");
    let second = lines.next().unwrap_or_default();
    assert!(
        second.starts_with("This library helps programs"),
        "{second}"
    );
    let languages = README.find("**Languages:**").unwrap_or(usize::MAX);
    let install = heading("## Install").unwrap_or_default();
    assert!(languages < install);
}

// Given README.md, when headings are found, then they come in the order of the page.
#[test]
fn main_headings_in_order() {
    let mut previous = 0;
    for name in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let position = heading(name);
        assert!(position.is_some(), "missing {name}");
        let position = position.unwrap_or_default();
        assert!(position > previous, "{name} is out of order");
        previous = position;
    }
}

// Given README.md, when the Install section is read, then it holds the cargo add command.
#[test]
fn install_has_cargo_add() {
    let install = heading("## Install").unwrap_or_default();
    let quick = heading("## Quick start").unwrap_or_default();
    assert!(install < quick);
    let section = README.get(install..quick).unwrap_or_default();
    assert!(section.contains("cargo add ricemath-descriptive-stats"));
    assert!(section.contains("ricemath-descriptive-stats = \"0.1\""));
    assert!(section.contains("use ricemath_descriptive_stats::"));
}

// Given README.md, when searched, then no repository-work text and no progress table occur.
#[test]
fn no_factory_or_progress_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
        "## Other languages",
        "not yet published",
        "| Status |",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given README.md, when the Release notes are read, then each release has a date and a link
// to the full changelog follows.
#[test]
fn release_notes_have_dates() {
    let start = heading("## Release notes").unwrap_or_default();
    let end = heading("## Help").unwrap_or_default();
    let section = README.get(start..end).unwrap_or_default();
    assert!(section.contains("### 0.1.2 — 2026-12-14"));
    assert!(section.contains("### 0.1.1 — 2026-12-08"));
    assert!(section.contains("### 0.1.0 — 2026-12-08"));
    assert!(section.find("### 0.1.2") < section.find("### 0.1.1"));
    assert!(section.find("### 0.1.1") < section.find("### 0.1.0"));
    assert!(section.contains("/blob/main/CHANGELOG.md"));
}

// Given README.md, when its end is read, then the footer holds the home page, the copyright
// and the licence.
#[test]
fn footer_is_present() {
    let tail = README
        .get(README.len().saturating_sub(700)..)
        .unwrap_or_default();
    assert!(tail.contains("[justanyone.com](https://justanyone.com)"));
    assert!(tail.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(tail.contains("MIT licence"));
    assert!(tail.contains("Apache Licence 2.0"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given README.md, when links are read, then each one is absolute or a link inside the page.
#[test]
fn links_are_absolute_or_inside_the_page() {
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "link {target}"
        );
    }
}

// Given README.md, when the Sources section is read, then it links PROVENANCE.md.
#[test]
fn sources_link_provenance() {
    let start = heading("## Sources").unwrap_or_default();
    let end = heading("## Release notes").unwrap_or_default();
    let section = README.get(start..end).unwrap_or_default();
    assert!(section.contains("/blob/main/PROVENANCE.md"));
    assert!(!section.contains("was read"));
}
