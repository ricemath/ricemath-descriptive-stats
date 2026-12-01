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

// Given the robust scale page, when its block runs, then its assertions pass.
#[test]
fn median_absolute_deviation_sn_qn_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{mad, mad_normal, qn, sn};
    let base = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut data = base;
    let mut scratch = [0.0_f64; 16];
    let raw = mad(&mut data, &mut scratch)?;
    let mut data2 = base;
    let normal = mad_normal(&mut data2, &mut scratch)?;
    let sn_scale = sn(&base, &mut scratch)?;
    let qn_scale = qn(&base, &mut scratch)?;
    println!("MAD {raw}, normal MAD {normal}, Sn {sn_scale}, Qn {qn_scale}");
    assert!((raw - 1.0).abs() < 1e-12);
    assert!(normal > raw);
    assert!(sn_scale > 0.0 && qn_scale > 0.0);
    Ok(())
}

// Given the Mann-Whitney page, when its first block runs, then its assertions pass.
#[test]
fn mann_whitney_and_wilcoxon_tests_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{Alternative, Method, mann_whitney};
    let x = [1.0_f64, 2.0, 3.0];
    let y = [4.0_f64, 5.0, 6.0, 7.0];
    let mut scratch = [0.0_f64; 16];
    let result = mann_whitney(
        &x,
        &y,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    println!("U {}, p {}", result.statistic, result.p_value);
    assert_eq!(result.statistic, 0.0);
    assert!((result.p_value - 2.0 / 35.0).abs() < 1e-12);
    Ok(())
}

// Given the Wilcoxon section, when its block runs, then its assertions pass.
#[test]
fn mann_whitney_and_wilcoxon_tests_block_2() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{Alternative, Method, ZeroMethod, wilcoxon};
    let differences = [1.5_f64, -0.5, 2.0, 3.0, -1.0, 4.0];
    let mut scratch = [0.0_f64; 32];
    let result = wilcoxon(
        &differences,
        ZeroMethod::Wilcox,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    println!("T+ {}, p {}", result.statistic, result.p_value);
    assert_eq!(result.statistic, 18.0);
    assert!(result.p_value > 0.0 && result.p_value <= 1.0);
    Ok(())
}

// Given the Fisher page, when its block runs, then its assertions pass.
#[test]
fn fisher_exact_test_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{Alternative, fisher_exact};
    let table = [[3_u64, 1], [1, 3]];
    let result = fisher_exact::<f64>(table, Alternative::TwoSided)?;
    println!("odds ratio {}, p {}", result.statistic, result.p_value);
    assert!((result.statistic - 9.0).abs() < 1e-12);
    assert!((result.p_value - 34.0 / 70.0).abs() < 1e-12);
    Ok(())
}

// Given the correlation page, when its block runs, then its assertions pass.
#[test]
fn pearson_spearman_kendall_correlations_block_1() -> Result<(), ricemath_stats::Error> {
    use ricemath_stats::{kendall_tau_b, pearson, spearman};
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [1.0_f64, 4.0, 9.0, 16.0, 25.0];
    let mut scratch = [0.0_f64; 15];
    let r = pearson(&x, &y)?;
    let rho = spearman(&x, &y, &mut scratch)?;
    let tau = kendall_tau_b(&x, &y)?;
    println!("Pearson {r}, Spearman {rho}, Kendall tau-b {tau}");
    assert!(r > 0.9 && r < 1.0);
    assert!((rho - 1.0).abs() < 1e-12);
    assert!((tau - 1.0).abs() < 1e-12);
    Ok(())
}

// Given the part 2 pages, when read, then every Rust block is copied in this file.
#[test]
fn guide_part_2_blocks_match_tests() {
    let pages = [
        (
            include_str!("../docs/guide/median-absolute-deviation-sn-qn.md"),
            1,
        ),
        (
            include_str!("../docs/guide/mann-whitney-and-wilcoxon-tests.md"),
            2,
        ),
        (include_str!("../docs/guide/fisher-exact-test.md"), 1),
        (
            include_str!("../docs/guide/pearson-spearman-kendall-correlations.md"),
            1,
        ),
    ];
    let source = include_str!("doc_examples.rs");
    for (page, count) in pages {
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), count);
        for block in blocks {
            let body = block.split_once("```").unwrap_or_default().0;
            for line in body.lines().filter(|l| !l.starts_with("println!")) {
                assert!(
                    source.contains(&format!("    {line}\n")),
                    "not copied: {line}"
                );
            }
        }
    }
}

// Given README.md and the guide pages, when links are read, then each target file exists.
#[test]
fn readme_and_guide_links_resolve() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![root.join("README.md")];
    if let Ok(entries) = std::fs::read_dir(root.join("docs/guide")) {
        for entry in entries.flatten() {
            files.push(entry.path());
        }
    }
    let mut checked = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let base = file.parent().unwrap_or(root);
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or_default();
            let path = target.split('#').next().unwrap_or_default();
            if path.is_empty() || path.starts_with("http") {
                continue;
            }
            checked += 1;
            assert!(
                base.join(path).exists(),
                "{}: broken link {target}",
                file.display()
            );
        }
    }
    assert!(checked > 20);
}

// Given the README task groups, when the index is read, then it links every guide page.
#[test]
fn guide_index_lists_every_page() {
    let index = include_str!("../docs/guide/index.md");
    assert!(index.contains("Which function do I need?"));
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name != "index.md" {
            assert!(index.contains(&format!("]({name})")), "index lacks {name}");
        }
    }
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
