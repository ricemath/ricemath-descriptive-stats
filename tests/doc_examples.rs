//! Runnable README examples and checks for the documentation acceptance criteria.

// Given the README quick start, when run through the public API, then its assertions pass.
#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{Bias, QuantileType, mean, median, quantile, variance};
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
        .split_once("## Functions\n")
        .and_then(|(_, section)| section.split_once("\n### `"));
    assert!(index.is_some(), "missing function index");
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
            let row = format!("| [`{name}`](#{name}) |");
            assert_eq!(index.matches(&row).count(), 1, "{name}");
            assert_eq!(
                readme.matches(&format!("### `{name}`\n")).count(),
                1,
                "{name}"
            );
        }
    }
}

// Given README sections and Rust blocks, when checked, then order and executable copies agree.
#[test]
fn readme_sections_and_example_match() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "# ricemath-descriptive-stats",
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
        let split = remaining.split_once(heading);
        assert!(split.is_some(), "missing or misplaced heading: {heading}");
        let (_, tail) = split.unwrap_or_default();
        remaining = tail;
    }
    let source = include_str!("doc_examples.rs");
    let mut checked = 0;
    for example in readme.split("```rust\n").skip(1) {
        let (body, _) = example.split_once("```").unwrap_or_default();
        let signature =
            (body.starts_with("pub ") || body.starts_with("fn ")) && !body.contains("fn main");
        if signature {
            continue;
        }
        let copied: Vec<String> = body
            .lines()
            .map(|line| {
                if line.is_empty() {
                    String::new()
                } else {
                    format!("            {line}")
                }
            })
            .collect();
        assert!(
            source.contains(&copied.join("\n")),
            "no tested copy:\n{body}"
        );
        checked += 1;
    }
    assert!(checked >= 50, "only {checked} examples");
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
fn sort_median_and_rank_ties_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{TieMethod, median, rank, sort_values};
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
fn hyndman_fan_quantiles_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{QuantileType, iqr, quantile, quantile_sorted};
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
fn mean_variance_and_moments_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{Bias, mean, variance, weighted_mean};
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
fn robust_location_estimators_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{hodges_lehmann, trimmed_mean, winsorized_mean};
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
fn median_absolute_deviation_sn_qn_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{mad, mad_normal, qn, sn};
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
fn mann_whitney_and_wilcoxon_tests_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{Alternative, Method, mann_whitney};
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
fn mann_whitney_and_wilcoxon_tests_block_2() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{Alternative, Method, ZeroMethod, wilcoxon};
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
fn fisher_exact_test_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{Alternative, fisher_exact};
    let table = [[3_u64, 1], [1, 3]];
    let result = fisher_exact::<f64>(table, Alternative::TwoSided)?;
    println!("odds ratio {}, p {}", result.statistic, result.p_value);
    assert!((result.statistic - 9.0).abs() < 1e-12);
    assert!((result.p_value - 34.0 / 70.0).abs() < 1e-12);
    Ok(())
}

// Given the correlation page, when its block runs, then its assertions pass.
#[test]
fn pearson_spearman_kendall_correlations_block_1() -> Result<(), ricemath_descriptive_stats::Error>
{
    use ricemath_descriptive_stats::{kendall_tau_b, pearson, spearman};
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

// Given the guide pages, when read, then every Rust block line is copied in this file.
#[test]
fn guide_pages_blocks_match_tests() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/guide");
    let source = include_str!("doc_examples.rs");
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let page = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for block in page.split("```rust\n").skip(1) {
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

fn string_field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key} = ")))
        .unwrap_or_default()
        .trim_matches('"')
}

// BEGIN README EXAMPLES (generated; each block is a copy of a README example)
mod readme_examples {
    use core::cell::RefCell;
    thread_local! {
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    // Shadows the standard macro in this module: it collects the printed text.
    macro_rules! println {
        ($($arg:tt)*) => {
            OUT.with(|out| {
                let mut out = out.borrow_mut();
                out.push_str(&format!($($arg)*));
                out.push('\n');
            })
        };
    }

    /// Returns the text block that follows `marker` in README.md.
    fn expected(marker: &str) -> String {
        let readme = include_str!("../README.md");
        let tail = readme
            .split_once(marker)
            .map(|(_, tail)| tail)
            .unwrap_or_default();
        let block = tail
            .split_once("```text\n")
            .map(|(_, block)| block)
            .unwrap_or_default();
        block
            .split_once("```")
            .map(|(text, _)| text)
            .unwrap_or_default()
            .to_string()
    }

    /// Runs one example and compares what it prints with the README text block.
    fn run(marker: &str, example: impl FnOnce() -> Result<(), ricemath_descriptive_stats::Error>) {
        OUT.with(|out| out.borrow_mut().clear());
        assert!(example().is_ok(), "{marker}: the example returned an error");
        let printed = OUT.with(|out| out.borrow().clone());
        assert_eq!(printed, expected(marker), "{marker}");
    }

    // Given the README example under `### `sort_values``, when it runs, then it prints the block after it.
    #[test]
    fn example_sort_values() {
        run(
            "### `sort_values`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::sort_values;
                let mut data = [3.0_f64, -1.0, 2.5];
                sort_values(&mut data)?;
                println!("{data:?}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `median``, when it runs, then it prints the block after it.
    #[test]
    fn example_median() {
        run(
            "### `median`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::median;
                let mut data = [7.0_f64, 1.0, 3.0, 5.0];
                let m = median(&mut data)?;
                println!("{m}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `rank``, when it runs, then it prints the block after it.
    #[test]
    fn example_rank() {
        run(
            "### `rank`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{TieMethod, rank};
                let data = [10.0_f64, 20.0, 10.0, 30.0];
                let mut order = [0_usize; 4];
                let mut out = [0.0_f64; 4];
                rank(&data, TieMethod::Average, &mut order, &mut out)?;
                println!("{out:?}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `quantile``, when it runs, then it prints the block after it.
    #[test]
    fn example_quantile() {
        run(
            "### `quantile`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{QuantileType, quantile};
                let mut data = [4.0_f64, 1.0, 3.0, 2.0];
                let q = quantile(&mut data, 0.9, QuantileType::Type7)?;
                println!("{q}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `quantile_sorted``, when it runs, then it prints the block after it.
    #[test]
    fn example_quantile_sorted() {
        run(
            "### `quantile_sorted`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{QuantileType, quantile_sorted};
                let data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];
                let q = quantile_sorted(&data, 0.25, QuantileType::Type7)?;
                println!("{q}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `iqr``, when it runs, then it prints the block after it.
    #[test]
    fn example_iqr() {
        run(
            "### `iqr`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{QuantileType, iqr};
                let mut data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];
                let spread = iqr(&mut data, QuantileType::Type7)?;
                println!("{spread}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `weighted_quantile``, when it runs, then it prints the block after it.
    #[test]
    fn example_weighted_quantile() {
        run(
            "### `weighted_quantile`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::weighted_quantile;
                let mut data = [3.0_f64, 1.0, 2.0];
                let mut weights = [1.0_f64, 2.0, 1.0];
                let q = weighted_quantile(&mut data, &mut weights, 0.5)?;
                println!("{q}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `weighted_quantile_sorted``, when it runs, then it prints the block after it.
    #[test]
    fn example_weighted_quantile_sorted() {
        run(
            "### `weighted_quantile_sorted`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::weighted_quantile_sorted;
                let data = [1.0_f64, 2.0, 3.0];
                let weights = [2.0_f64, 1.0, 1.0];
                let q = weighted_quantile_sorted(&data, &weights, 0.75)?;
                println!("{q}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `weighted_median``, when it runs, then it prints the block after it.
    #[test]
    fn example_weighted_median() {
        run(
            "### `weighted_median`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::weighted_median;
                let mut data = [3.0_f64, 1.0, 2.0];
                let mut weights = [1.0_f64, 1.0, 4.0];
                let m = weighted_median(&mut data, &mut weights)?;
                println!("{m}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `mean``, when it runs, then it prints the block after it.
    #[test]
    fn example_mean() {
        run(
            "### `mean`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::mean;
                let data = [2.0_f64, 4.0, 4.0, 5.0, 9.0];
                let m = mean(&data)?;
                println!("{m}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `variance``, when it runs, then it prints the block after it.
    #[test]
    fn example_variance() {
        run(
            "### `variance`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Bias, variance};
                let data = [2.0_f64, 4.0, 4.0, 5.0, 9.0];
                let v = variance(&data, Bias::Corrected)?;
                println!("{v}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `skewness``, when it runs, then it prints the block after it.
    #[test]
    fn example_skewness() {
        run(
            "### `skewness`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Bias, skewness};
                let data = [2.0_f64, 4.0, 4.0, 5.0, 9.0];
                let g = skewness(&data, Bias::Biased)?;
                println!("{g:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `kurtosis``, when it runs, then it prints the block after it.
    #[test]
    fn example_kurtosis() {
        run(
            "### `kurtosis`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Bias, kurtosis};
                let data = [1.0_f64, 2.0, 2.0, 3.0, 3.0, 3.0, 4.0, 9.0];
                let k = kurtosis(&data, Bias::Corrected)?;
                println!("{k:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `weighted_mean``, when it runs, then it prints the block after it.
    #[test]
    fn example_weighted_mean() {
        run(
            "### `weighted_mean`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::weighted_mean;
                let data = [1.0_f64, 2.0, 3.0];
                let weights = [1.0_f64, 1.0, 2.0];
                let m = weighted_mean(&data, &weights)?;
                println!("{m}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `weighted_variance``, when it runs, then it prints the block after it.
    #[test]
    fn example_weighted_variance() {
        run(
            "### `weighted_variance`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::weighted_variance;
                let data = [1.0_f64, 2.0, 3.0];
                let weights = [1.0_f64, 1.0, 2.0];
                let v = weighted_variance(&data, &weights)?;
                println!("{v}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `weighted_variance_frequency``, when it runs, then it prints the block after it.
    #[test]
    fn example_weighted_variance_frequency() {
        run(
            "### `weighted_variance_frequency`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::weighted_variance_frequency;
                let data = [1.0_f64, 2.0, 3.0];
                let counts = [2.0_f64, 1.0, 1.0];
                let v = weighted_variance_frequency(&data, &counts)?;
                println!("{v:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `weighted_variance_reliability``, when it runs, then it prints the block after it.
    #[test]
    fn example_weighted_variance_reliability() {
        run(
            "### `weighted_variance_reliability`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::weighted_variance_reliability;
                let data = [1.0_f64, 2.0, 3.0];
                let weights = [0.5_f64, 1.0, 1.5];
                let v = weighted_variance_reliability(&data, &weights)?;
                println!("{v:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `trimmed_mean``, when it runs, then it prints the block after it.
    #[test]
    fn example_trimmed_mean() {
        run(
            "### `trimmed_mean`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::trimmed_mean;
                let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
                let m = trimmed_mean(&mut data, 0.2)?;
                println!("{m}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `winsorized_mean``, when it runs, then it prints the block after it.
    #[test]
    fn example_winsorized_mean() {
        run(
            "### `winsorized_mean`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::winsorized_mean;
                let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
                let m = winsorized_mean(&mut data, 0.2)?;
                println!("{m}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `hodges_lehmann``, when it runs, then it prints the block after it.
    #[test]
    fn example_hodges_lehmann() {
        run(
            "### `hodges_lehmann`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::hodges_lehmann;
                let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
                let mut scratch = [0.0_f64; 15];
                let h = hodges_lehmann(&data, &mut scratch)?;
                println!("{h}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `hodges_lehmann_shift``, when it runs, then it prints the block after it.
    #[test]
    fn example_hodges_lehmann_shift() {
        run(
            "### `hodges_lehmann_shift`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::hodges_lehmann_shift;
                let x = [5.0_f64, 6.0, 7.0];
                let y = [1.0_f64, 2.0, 4.0];
                let mut scratch = [0.0_f64; 9];
                let shift = hodges_lehmann_shift(&x, &y, &mut scratch)?;
                println!("{shift}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `mad``, when it runs, then it prints the block after it.
    #[test]
    fn example_mad() {
        run(
            "### `mad`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::mad;
                let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
                let mut scratch = [0.0_f64; 5];
                let m = mad(&mut data, &mut scratch)?;
                println!("{m}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `mad_normal``, when it runs, then it prints the block after it.
    #[test]
    fn example_mad_normal() {
        run(
            "### `mad_normal`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::mad_normal;
                let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
                let mut scratch = [0.0_f64; 5];
                let m = mad_normal(&mut data, &mut scratch)?;
                println!("{m:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `sn``, when it runs, then it prints the block after it.
    #[test]
    fn example_sn() {
        run(
            "### `sn`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::sn;
                let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
                let mut scratch = [0.0_f64; 10];
                let s = sn(&data, &mut scratch)?;
                println!("{s:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `qn``, when it runs, then it prints the block after it.
    #[test]
    fn example_qn() {
        run(
            "### `qn`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::qn;
                let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
                let mut scratch = [0.0_f64; 10];
                let s = qn(&data, &mut scratch)?;
                println!("{s:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `mann_whitney``, when it runs, then it prints the block after it.
    #[test]
    fn example_mann_whitney() {
        run(
            "### `mann_whitney`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Alternative, Method, mann_whitney};
                let x = [1.1_f64, 2.3, 3.2, 4.8];
                let y = [5.0_f64, 6.1, 7.4, 8.2, 9.9];
                let mut scratch = [0.0_f64; 20];
                let r = mann_whitney(
                    &x,
                    &y,
                    Alternative::TwoSided,
                    Method::Exact,
                    false,
                    &mut scratch,
                )?;
                println!("U = {}, p = {:.6}", r.statistic, r.p_value);
                Ok(())
            },
        );
    }

    // Given the README example under `### `wilcoxon``, when it runs, then it prints the block after it.
    #[test]
    fn example_wilcoxon() {
        run(
            "### `wilcoxon`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Alternative, Method, ZeroMethod, wilcoxon};
                let diffs = [1.5_f64, -0.5, 2.0, 3.5, -1.0, 4.0];
                let mut scratch = [0.0_f64; 20];
                let r = wilcoxon(
                    &diffs,
                    ZeroMethod::Wilcox,
                    Alternative::TwoSided,
                    Method::Exact,
                    false,
                    &mut scratch,
                )?;
                println!("T+ = {}, p = {:.6}", r.statistic, r.p_value);
                Ok(())
            },
        );
    }

    // Given the README example under `### `fisher_exact``, when it runs, then it prints the block after it.
    #[test]
    fn example_fisher_exact() {
        run(
            "### `fisher_exact`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Alternative, fisher_exact};
                let r = fisher_exact::<f64>([[8, 2], [1, 5]], Alternative::TwoSided)?;
                println!("odds ratio = {}, p = {:.6}", r.statistic, r.p_value);
                Ok(())
            },
        );
    }

    // Given the README example under `### `fisher_conditional_odds_ratio``, when it runs, then it prints the block after it.
    #[test]
    fn example_fisher_conditional_odds_ratio() {
        run(
            "### `fisher_conditional_odds_ratio`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::fisher_conditional_odds_ratio;
                let odds = fisher_conditional_odds_ratio::<f64>([[8, 2], [1, 5]])?;
                println!("{odds:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `fisher_odds_ratio_interval``, when it runs, then it prints the block after it.
    #[test]
    fn example_fisher_odds_ratio_interval() {
        run(
            "### `fisher_odds_ratio_interval`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Alternative, fisher_odds_ratio_interval};
                let (low, high) = fisher_odds_ratio_interval::<f64>(
                    [[8, 2], [1, 5]],
                    0.95,
                    Alternative::TwoSided,
                )?;
                println!("{low:.6} to {high:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `pearson``, when it runs, then it prints the block after it.
    #[test]
    fn example_pearson() {
        run(
            "### `pearson`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::pearson;
                let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
                let y = [2.0_f64, 4.1, 5.9, 8.2, 9.8];
                let r = pearson(&x, &y)?;
                println!("{r:.6}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `spearman``, when it runs, then it prints the block after it.
    #[test]
    fn example_spearman() {
        run(
            "### `spearman`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::spearman;
                let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
                let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
                let mut scratch = [0.0_f64; 15];
                let rho = spearman(&x, &y, &mut scratch)?;
                println!("{rho}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `kendall_tau_b``, when it runs, then it prints the block after it.
    #[test]
    fn example_kendall_tau_b() {
        run(
            "### `kendall_tau_b`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::kendall_tau_b;
                let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
                let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
                let tau = kendall_tau_b(&x, &y)?;
                println!("{tau}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `kendall_tau_b_merge``, when it runs, then it prints the block after it.
    #[test]
    fn example_kendall_tau_b_merge() {
        run(
            "### `kendall_tau_b_merge`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::kendall_tau_b_merge;
                let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
                let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
                let mut scratch = [0.0_f64; 15];
                let tau = kendall_tau_b_merge(&x, &y, &mut scratch)?;
                println!("{tau}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `pearson_test``, when it runs, then it prints the block after it.
    #[test]
    fn example_pearson_test() {
        run(
            "### `pearson_test`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Alternative, pearson_test};
                let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
                let y = [2.0_f64, 4.1, 5.9, 8.2, 9.8];
                let r = pearson_test(&x, &y, Alternative::TwoSided)?;
                println!("r = {:.6}, p = {:.6e}", r.statistic, r.p_value);
                Ok(())
            },
        );
    }

    // Given the README example under `### `spearman_test``, when it runs, then it prints the block after it.
    #[test]
    fn example_spearman_test() {
        run(
            "### `spearman_test`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Alternative, spearman_test};
                let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
                let y = [5.0_f64, 6.0, 7.0, 8.0, 7.5];
                let mut scratch = [0.0_f64; 15];
                let r = spearman_test(&x, &y, Alternative::TwoSided, &mut scratch)?;
                println!("rho = {:.6}, p = {:.6}", r.statistic, r.p_value);
                Ok(())
            },
        );
    }

    // Given the README example under `### `from_number``, when it runs, then it prints the block after it.
    #[test]
    fn example_from_number() {
        run(
            "### `from_number`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::QuantileType;
                println!("{:?}", QuantileType::from_number(7));
                println!("{:?}", QuantileType::from_number(10));
                Ok(())
            },
        );
    }

    // Given the README example under `### `number``, when it runs, then it prints the block after it.
    #[test]
    fn example_number() {
        run(
            "### `number`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::QuantileType;
                println!("{}", QuantileType::Type7.number());
                Ok(())
            },
        );
    }

    // Given the README example under `### `from_f64``, when it runs, then it prints the block after it.
    #[test]
    fn example_from_f64() {
        run(
            "### `from_f64`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                let x = <f32 as Float>::from_f64(0.1);
                println!("{x}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `to_f64``, when it runs, then it prints the block after it.
    #[test]
    fn example_to_f64() {
        run(
            "### `to_f64`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                let x = Float::to_f64(0.5_f32);
                println!("{x}");
                Ok(())
            },
        );
    }

    // Given the README example under `### `abs``, when it runs, then it prints the block after it.
    #[test]
    fn example_abs() {
        run(
            "### `abs`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{}", Float::abs(-2.5_f64));
                Ok(())
            },
        );
    }

    // Given the README example under `### `min``, when it runs, then it prints the block after it.
    #[test]
    fn example_min() {
        run(
            "### `min`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{}", Float::min(2.0_f64, 3.0));
                Ok(())
            },
        );
    }

    // Given the README example under `### `max``, when it runs, then it prints the block after it.
    #[test]
    fn example_max() {
        run(
            "### `max`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{}", Float::max(2.0_f64, 3.0));
                Ok(())
            },
        );
    }

    // Given the README example under `### `floor``, when it runs, then it prints the block after it.
    #[test]
    fn example_floor() {
        run(
            "### `floor`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{}", Float::floor(2.7_f64));
                Ok(())
            },
        );
    }

    // Given the README example under `### `mul_add``, when it runs, then it prints the block after it.
    #[test]
    fn example_mul_add() {
        run(
            "### `mul_add`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{}", Float::mul_add(2.0_f64, 3.0, 1.0));
                Ok(())
            },
        );
    }

    // Given the README example under `### `sqrt``, when it runs, then it prints the block after it.
    #[test]
    fn example_sqrt() {
        run(
            "### `sqrt`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{:.6}", Float::sqrt(2.0_f64));
                Ok(())
            },
        );
    }

    // Given the README example under `### `exp``, when it runs, then it prints the block after it.
    #[test]
    fn example_exp() {
        run(
            "### `exp`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{:.6}", Float::exp(1.0_f64));
                Ok(())
            },
        );
    }

    // Given the README example under `### `ln``, when it runs, then it prints the block after it.
    #[test]
    fn example_ln() {
        run(
            "### `ln`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{:.6}", Float::ln(10.0_f64));
                Ok(())
            },
        );
    }

    // Given the README example under `### `ln_gamma``, when it runs, then it prints the block after it.
    #[test]
    fn example_ln_gamma() {
        run(
            "### `ln_gamma`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{:.6}", Float::ln_gamma(5.0_f64));
                Ok(())
            },
        );
    }

    // Given the README example under `### `erfc``, when it runs, then it prints the block after it.
    #[test]
    fn example_erfc() {
        run(
            "### `erfc`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{:.6}", Float::erfc(0.5_f64));
                Ok(())
            },
        );
    }

    // Given the README example under `### `total_cmp``, when it runs, then it prints the block after it.
    #[test]
    fn example_total_cmp() {
        run(
            "### `total_cmp`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{:?}", Float::total_cmp(&1.0_f64, &2.0));
                Ok(())
            },
        );
    }

    // Given the README example under `### `is_nan``, when it runs, then it prints the block after it.
    #[test]
    fn example_is_nan() {
        run(
            "### `is_nan`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{}", Float::is_nan(f64::NAN));
                Ok(())
            },
        );
    }

    // Given the README example under `### `is_finite``, when it runs, then it prints the block after it.
    #[test]
    fn example_is_finite() {
        run(
            "### `is_finite`",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::Float;
                println!("{}", Float::is_finite(f64::INFINITY));
                Ok(())
            },
        );
    }

    // Given the README example under `### Get a result`, when it runs, then it prints the block after it.
    #[test]
    fn example_get_a_result() {
        run(
            "### Get a result",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{
                    Bias, Error, QuantileType, mean, median, quantile, variance,
                };

                fn main() -> Result<(), Error> {
                    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
                    let average = mean(&data)?;
                    let sample_variance = variance(&data, Bias::Corrected)?;
                    let center = median(&mut data)?;
                    let upper_quartile = quantile(&mut data, 0.75, QuantileType::Type7)?;
                    println!("mean = {average}");
                    println!("variance = {sample_variance:.6}");
                    println!("median = {center}");
                    println!("upper quartile = {upper_quartile}");
                    Ok(())
                }
                main()
            },
        );
    }

    // Given the README example under `### Handle an error`, when it runs, then it prints the block after it.
    #[test]
    fn example_handle_an_error() {
        run(
            "### Handle an error",
            || -> Result<(), ricemath_descriptive_stats::Error> {
                use ricemath_descriptive_stats::{Error, mean};

                fn main() {
                    let empty: [f64; 0] = [];
                    match mean(&empty) {
                        Ok(value) => println!("mean = {value}"),
                        Err(Error::InvalidInput { name, reason }) => {
                            println!("bad input {name}: {reason}")
                        }
                        Err(error) => println!("error: {error}"),
                    }
                }
                main();
                Ok(())
            },
        );
    }
}
// END README EXAMPLES
