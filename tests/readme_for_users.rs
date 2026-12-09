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

// Given README.md, when the line after the title is read, then a plain description follows.
#[test]
fn description_follows_title() {
    let mut lines = README
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty());
    let first = lines.next().unwrap_or_default();
    assert!(first.starts_with("This crate calculates"), "{first}");
}

// Given README.md, when headings are found, then Install, Example and Citations come in order.
#[test]
fn main_headings_in_order() {
    let install = heading("## Install");
    let example = heading("## Example");
    let citations = heading("## Citations and licence");
    assert!(install.is_some() && example.is_some() && citations.is_some());
    assert!(install < example && example < citations);
    let languages = heading("## Other languages");
    if languages.is_some() {
        assert!(example < languages && languages < citations);
    }
}

// Given README.md, when the Install section is read, then it holds the cargo add command.
#[test]
fn install_has_cargo_add() {
    let install = heading("## Install").unwrap_or_default();
    let example = heading("## Example").unwrap_or_default();
    assert!(install < example);
    let section = README.get(install..example).unwrap_or_default();
    assert!(section.contains("cargo add ricemath-descriptive-stats"));
    assert!(section.contains("ricemath-descriptive-stats = \"0.1\""));
}

// Given README.md, when searched, then no repository-work or publish-state text occurs.
#[test]
fn no_factory_or_publish_text() {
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
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given README.md, when Other languages is read, then each language has a header, status and link.
#[test]
fn every_language_has_header_status_and_link() {
    let start = heading("## Other languages").unwrap_or_default();
    let end = heading("## Citations and licence").unwrap_or_default();
    assert!(start < end, "missing Other languages section");
    let section = README.get(start..end).unwrap_or_default();
    let mut previous = 0;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let found = section.find(&format!("{header}\n"));
        assert!(found.is_some(), "missing {header}");
        let position = found.unwrap_or_default();
        assert!(position >= previous, "{header} is out of order");
        previous = position;
        let body = section
            .get(position + header.len()..)
            .unwrap_or_default()
            .split("\n### ")
            .next()
            .unwrap_or_default();
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: complete.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("]({document})")),
            "{header} has no link"
        );
    }
}
