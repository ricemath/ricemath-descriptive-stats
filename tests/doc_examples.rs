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

// Given the sort, median and rank page, when its block runs, then its assertions pass.
#[test]
fn sort_median_and_rank_ties_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{TieMethod, median, rank, sort_values};
    let data = [20.0_f64, 10.0, 20.0, 30.0];
    let mut sorted = data;
    sort_values(&mut sorted)?;
    let mut copy = data;
    let center = median(&mut copy)?;
    let (mut order, mut ranks) = ([0_usize; 4], [0.0_f64; 4]);
    rank(&data, TieMethod::Average, &mut order, &mut ranks)?;
    println!("sorted {sorted:?}, median {center}, ranks {ranks:?}");
    assert_eq!(sorted, [10.0, 20.0, 20.0, 30.0]);
    assert_eq!(center, 20.0);
    assert_eq!(ranks, [2.5, 1.0, 2.5, 4.0]);
    Ok(())
}

// Given the quantile page, when its block runs, then its assertions pass.
#[test]
fn hyndman_fan_quantiles_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{QuantileType, iqr, quantile, quantile_sorted};
    let mut data = [10.0_f64, 1.0, 3.0, 4.0, 2.0];
    let q1 = quantile(&mut data, 0.25, QuantileType::Type7)?;
    let q1_again = quantile_sorted(&data, 0.25, QuantileType::Type7)?;
    let spread = iqr(&mut data, QuantileType::Type7)?;
    println!("Q1 {q1}, IQR {spread}");
    assert_eq!(q1, 2.0);
    assert_eq!(q1_again, q1);
    assert_eq!(spread, 2.0);
    Ok(())
}

// Given the mean and variance page, when its block runs, then its assertions pass.
#[test]
fn mean_variance_and_moments_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{Bias, mean, variance, weighted_mean};
    let data = [2.0_f64, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
    let average = mean(&data)?;
    let population = variance(&data, Bias::Biased)?;
    let sample = variance(&data, Bias::Corrected)?;
    let weighted = weighted_mean(&data, &[1.0; 8])?;
    println!("mean {average}, variance {population} (biased), {sample} (corrected)");
    assert_eq!(average, 5.0);
    assert!((population - 4.0).abs() < 1e-12);
    assert!((sample - 32.0 / 7.0).abs() < 1e-12);
    assert!((weighted - average).abs() < 1e-12);
    Ok(())
}

// Given the robust location page, when its block runs, then its assertions pass.
#[test]
fn robust_location_estimators_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{hodges_lehmann, trimmed_mean, winsorized_mean};
    let base = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut a = base;
    let trimmed = trimmed_mean(&mut a, 0.2)?;
    let mut b = base;
    let winsorized = winsorized_mean(&mut b, 0.2)?;
    let mut scratch = [0.0_f64; 15];
    let hl = hodges_lehmann(&base, &mut scratch)?;
    println!("trimmed {trimmed}, winsorized {winsorized}, Hodges-Lehmann {hl}");
    assert!((trimmed - 3.0).abs() < 1e-12);
    assert!((winsorized - 3.0).abs() < 1e-12);
    assert!((hl - 3.0).abs() < 1e-12);
    Ok(())
}

// Given the guide pages, when read, then each has one Rust block that is copied in this file.
#[test]
fn guide_pages_blocks_match_tests() {
    let pages = [
        include_str!("../docs/guide/sort-median-and-rank-ties.md"),
        include_str!("../docs/guide/hyndman-fan-quantiles.md"),
        include_str!("../docs/guide/mean-variance-and-moments.md"),
        include_str!("../docs/guide/robust-location-estimators.md"),
    ];
    for page in pages {
        assert!(page.lines().count() <= 70);
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        let body = blocks
            .first()
            .and_then(|b| b.split_once("```"))
            .unwrap_or_default()
            .0;
        let mut copied = String::new();
        for line in body.lines().filter(|l| !l.starts_with("println!")) {
            copied.push_str("    ");
            copied.push_str(line);
            copied.push('\n');
        }
        let source = include_str!("doc_examples.rs");
        let ok = body
            .lines()
            .filter(|l| !l.starts_with("println!"))
            .all(|l| source.contains(&format!("    {l}\n")));
        assert!(ok, "block not copied: {copied}");
    }
}

fn string_field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = ")))
        .unwrap_or_default()
        .trim_matches('"')
}
