//! Runnable README examples and checks for the documentation acceptance criteria.

// Given the README quick start, when run through the public API, then its assertions pass.
#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{Bias, QuantileType, mean, median, quantile, variance};
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    let average = mean(&data)?;
    let sample_variance = variance(&data, Bias::Corrected)?;
    let center = median(&mut data)?;
    let upper_quartile = quantile(&mut data, 0.75, QuantileType::Type7)?;
    assert_eq!(average, 2.5);
    assert_eq!(center, 2.5);
    assert!(sample_variance > 0.0 && upper_quartile >= center);
    Ok(())
}

// Given crate-root re-exports, when reading the function index, then every function appears once.
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let index = readme
        .split_once("## Function index\n")
        .and_then(|(_, section)| section.split_once("\n## "));
    assert!(index.is_some(), "missing function index section");
    let (index, _) = index.unwrap_or_default();
    let root = include_str!("../src/lib.rs");
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((module, exports)) = line.trim_start_matches("pub use ").split_once("::{") else {
            continue;
        };
        if ["error", "float", "generated::consts", "types"].contains(&module) {
            continue;
        }
        for name in exports.trim_end_matches("};").split(',').map(str::trim) {
            assert_eq!(index.matches(&format!("| `{name}` |")).count(), 1, "{name}");
        }
    }
}

// Given README sections and Rust blocks, when checked, then order and executable copies agree.
#[test]
fn readme_sections_and_example_match() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "# ricemath-stats",
        "## What you can compute",
        "## Install and compute sample statistics",
        "## Function index",
        "## Handle errors and choose a float type",
        "## Accuracy and validation",
        "## Citations and licence",
    ] {
        let split = remaining.split_once(heading);
        assert!(split.is_some(), "missing or misplaced heading: {heading}");
        let (_, tail) = split.unwrap_or_default();
        remaining = tail;
    }
    let examples: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(examples.len(), 1);
    for example in examples {
        let split = example.split_once("```");
        assert!(split.is_some(), "unclosed Rust example");
        let (body, _) = split.unwrap_or_default();
        assert_eq!(body.lines().count(), 10);
        let mut copied = String::new();
        for line in body.lines() {
            copied.push_str("    ");
            copied.push_str(line);
            copied.push('\n');
        }
        assert!(include_str!("doc_examples.rs").contains(&copied));
    }
}

// Given discovery metadata, when checked, then descriptions and topic counts meet the limits.
#[test]
fn package_and_repository_metadata_limits() {
    let cargo = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (text, limit) in [(cargo, 200), (metadata, 350)] {
        let description = string_field(text, "description");
        assert!(!description.is_empty() && description.chars().count() <= limit);
    }
    for (text, key, min, max) in [
        (cargo, "keywords", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let field = string_field(text, key);
        let values: Vec<_> = field.split('"').skip(1).step_by(2).collect();
        assert!((min..=max).contains(&values.len()), "{key}");
        if key != "search_phrases" {
            assert!(values.iter().all(|value| {
                value
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            }));
        }
    }
    assert_eq!(
        string_field(cargo, "categories"),
        "[\"science\", \"mathematics\", \"no-std\"]"
    );
}

fn string_field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = ")))
        .unwrap_or_default()
        .trim_matches('"')
}
