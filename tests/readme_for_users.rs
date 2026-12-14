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

// Given README.md, when its start is read, then the Languages line and the description come first.
#[test]
fn languages_and_description_precede_install() {
    let install = heading("## Install").unwrap_or_default();
    let start = README.get(..install).unwrap_or_default();
    let languages = start.find("**Languages:**");
    let description = start.find("This library helps programs describe a set of numbers");
    assert!(languages.is_some() && description.is_some());
    assert!(languages < description);
}

// Given README.md, when headings are found, then the sections come in the agreed order.
#[test]
fn main_headings_in_order() {
    let names = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut previous = 0;
    for name in names {
        let found = heading(name);
        assert!(found.is_some(), "missing {name}");
        let position = found.unwrap_or_default();
        assert!(position > previous, "{name} is out of order");
        previous = position;
    }
}

// Given README.md, when the Install section is read, then it holds the cargo add command.
#[test]
fn install_has_cargo_add() {
    let install = heading("## Install").unwrap_or_default();
    let next = heading("## Quick start").unwrap_or_default();
    assert!(install < next);
    let section = README.get(install..next).unwrap_or_default();
    assert!(section.contains("cargo add ricemath-descriptive-stats"));
    assert!(section.contains("ricemath-descriptive-stats = \"0.1\""));
    assert!(section.contains("ricemath_descriptive_stats"));
}

// Given README.md, when searched, then no repository-work or banned text occurs.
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
        "Other languages",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given README.md, when searched, then release notes have dates and the footer is present.
#[test]
fn release_notes_and_footer() {
    assert!(README.contains("### Rust 0.1.1 (2026-12-08)"));
    assert!(README.contains("### Rust 0.1.0 (2026-12-08)"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.contains("LICENSE-MIT") && README.contains("LICENSE-APACHE"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

// Given README.md, when a function section is read, then it has every field of the form.
#[test]
fn every_function_section_has_all_fields() {
    let mut count = 0;
    for section in README.split("\n### `").skip(1) {
        let section = section.split("\n## ").next().unwrap_or_default();
        for field in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(
                section.contains(field),
                "{field} is missing in {section:.40}"
            );
        }
        count += 1;
    }
    assert!(count >= 50, "only {count} sections");
}

// Given README.md, when the Sources section is read, then it does not claim that a paper was read.
#[test]
fn sources_do_not_claim_reading() {
    let start = heading("## Sources").unwrap_or_default();
    let end = heading("## Release notes").unwrap_or_default();
    let section = README.get(start..end).unwrap_or_default();
    assert!(section.contains("Nobody read the text of these papers"));
    assert!(section.contains("PROVENANCE.md"));
}
