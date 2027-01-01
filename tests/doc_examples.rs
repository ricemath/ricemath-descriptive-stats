//! Runnable README examples and checks for the documentation acceptance criteria.

/// Removes the indentation of each line, so that a copy in this file equals the README text.
fn trimmed_lines(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        out.push_str(line.trim());
        out.push('\n');
    }
    out
}

/// Gives the nth Rust program of a README part, and the printed text that follows it.
fn readme_example(marker: &str, nth: usize) -> (String, String) {
    let readme = include_str!("../README.md");
    let tail = readme
        .split_once(marker)
        .map(|(_, tail)| tail)
        .unwrap_or_default();
    let part = tail
        .get(..tail.find("\n#").unwrap_or(tail.len()))
        .unwrap_or_default();
    let part = part
        .split_once("**Example:**")
        .map_or(part, |(_, after)| after);
    let block = part.split("```rust\n").nth(nth + 1).unwrap_or_default();
    let (program, rest) = block.split_once("```\n").unwrap_or_default();
    let output = rest
        .split_once("```text\n")
        .and_then(|(_, text)| text.split_once("```"))
        .map(|(text, _)| text)
        .unwrap_or_default();
    (program.to_string(), output.to_string())
}

/// Checks that the README program has a tested copy here, and that its output is the README text.
fn check_example(marker: &str, nth: usize, printed: &str) {
    let (program, output) = readme_example(marker, nth);
    assert!(!program.is_empty(), "no example after {marker}");
    assert!(!output.is_empty(), "no printed result after {marker}");
    assert_eq!(printed, output, "{marker}");
    let source = trimmed_lines(include_str!("doc_examples.rs"));
    assert!(
        source.contains(&trimmed_lines(&program)),
        "no tested copy of the example after {marker}"
    );
}

/// Reads the printed result for one worked example heading.
fn worked_result<'a>(page: &'a str, heading: &str) -> Option<&'a str> {
    let section = page.split_once(heading)?.1;
    let section = section.split("\n## ").next()?;
    let block = section.split_once("Printed result:\n\n```text\n")?.1;
    Some(block.split_once("```\n")?.0)
}

/// Confirms that an example output agrees with its documented printed result.
fn worked_output_matches(page: &str, heading: &str, printed: &str) -> bool {
    worked_result(page, heading).is_some_and(|expected| expected == printed)
}

// Given a changed documented result, when the example is checked, then it is rejected.
#[test]
fn worked_example_rejects_wrong_printed_result() {
    let page = "## Sample\n\nPrinted result:\n\n```text\nmedian = 20 minutes\n```\n";
    assert!(!worked_output_matches(
        page,
        "## Sample\n",
        "median = 21 minutes\n"
    ));
}

// Given the worked examples page, when its Rust examples run, then their printed results match.
#[test]
fn worked_examples_run_and_match_page() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{median, pearson, trimmed_mean};

    let page = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/pages/examples.md"),
    )
    .expect("worked examples page exists");
    for heading in [
        "## Find a typical delivery time\n",
        "## Estimate a usual repair time\n",
        "## Check whether two readings rise together\n",
    ] {
        let section = page.split_once(heading).expect("worked example heading").1;
        let section = section.split("\n## ").next().unwrap_or_default();
        assert!(section.contains("```rust\n"), "{heading} lacks Rust code");
        assert!(
            section.contains("```python\n"),
            "{heading} lacks Python code"
        );
        assert!(
            section.contains("Printed result:"),
            "{heading} lacks output"
        );
    }
    let mut minutes = [10.0_f64, 20.0, 20.0, 40.0];
    let typical = median(&mut minutes)?;
    let printed = format!("median = {typical} minutes\n");
    assert!(worked_output_matches(
        &page,
        "## Find a typical delivery time\n",
        &printed
    ));

    let mut hours = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let usual = trimmed_mean(&mut hours, 0.2)?;
    let printed = format!("trimmed mean = {usual} hours\n");
    assert!(worked_output_matches(
        &page,
        "## Estimate a usual repair time\n",
        &printed
    ));

    let first = [1.0_f64, 2.0, 3.0, 4.0];
    let second = [2.0_f64, 4.0, 6.0, 8.0];
    let relation = pearson(&first, &second)?;
    let printed = format!("Pearson correlation = {relation:.0}\n");
    assert!(worked_output_matches(
        &page,
        "## Check whether two readings rise together\n",
        &printed
    ));
    Ok(())
}

/// The functions that `src/generated/` declares; their documentation comes from the plain function.
fn generated_names() -> Vec<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for line in text.lines() {
            let rest = line
                .strip_prefix("pub fn ")
                .or_else(|| line.strip_prefix("pub const fn "));
            names.extend(
                rest.and_then(|r| r.split(['(', '<']).next())
                    .map(str::to_string),
            );
        }
    }
    names
}

// Given crate-root re-exports, when reading the function index, then every function appears once.
#[rustfmt::skip]
#[test]
fn readme_indexes_every_root_function() {
    let readme = include_str!("../README.md");
    let index = readme
        .split_once("### Function index\n")
        .and_then(|(_, section)| section.split_once("\n### "));
    assert!(index.is_some(), "missing function index section");
    let (index, _) = index.unwrap_or_default();
    let root = include_str!("../src/lib.rs");
    let generated = generated_names();
    let mut checked = 0;
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((module, exports)) = line.trim_start_matches("pub use ").split_once("::{") else {
            continue;
        };
        if ["error", "float", "generated::consts", "number", "types"].contains(&module) {
            continue;
        }
        for name in exports.trim_end_matches("};").split(',').map(str::trim) {
            if generated.iter().any(|g| g == name) {
                continue;
            }
            assert_eq!(
                index
                    .matches(&format!("- [`{name}`](#{name}): returns "))
                    .count(),
                1,
                "{name}"
            );
            checked += 1;
        }
    }
    assert!(checked >= 30);
    assert_eq!(index.matches("\n- [`").count(), 72);
}

// Given README.md, when compared with the public functions, then each has a full section.
#[test]
fn readme_every_function_has_all_fields() {
    let readme = include_str!("../README.md");
    let root = include_str!("../src/lib.rs");
    let mut names = vec!["from_number", "number", "sqrt", "ln_gamma", "is_finite"];
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((module, exports)) = line.trim_start_matches("pub use ").split_once("::{") else {
            continue;
        };
        if !["error", "float", "generated::consts", "number", "types"].contains(&module) {
            names.extend(exports.trim_end_matches("};").split(',').map(str::trim));
        }
    }
    let generated = generated_names();
    names.retain(|name| !generated.iter().any(|g| g == name));
    assert!(names.len() > 30);
    for name in names {
        let tail = readme
            .split_once(&format!("\n### `{name}`\n"))
            .map(|(_, tail)| tail)
            .unwrap_or_default();
        let section = tail.split("\n#").next().unwrap_or_default();
        for field in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(section.contains(field), "{name} lacks {field}");
        }
    }
}

// Given README sections, when the headings are read, then they come in the order of the page.
#[test]
fn readme_sections_in_order() {
    let readme = include_str!("../README.md");
    let mut remaining = readme;
    for heading in [
        "# ricemath-descriptive-stats",
        "\n## Install\n",
        "\n## Quick start\n",
        "\n## Functions\n",
        "\n## Errors\n",
        "\n## Number types\n",
        "\n## Accuracy\n",
        "\n## Sources\n",
        "\n## Release notes\n",
        "\n## Help\n",
        "<!-- user-page -->",
    ] {
        let split = remaining.split_once(heading);
        assert!(split.is_some(), "missing or misplaced heading: {heading}");
        let (_, tail) = split.unwrap_or_default();
        remaining = tail;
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

// Given the uncertainty page, when its plain call runs, then the mean is 2.5.
#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use num_core::measured::Measured;
    use ricemath_descriptive_stats::location::trimmed_mean_u;
    let data = [1.0_f64, 2.0, 4.0, 10.0].map(|x| Measured::new(x, 0.1).unwrap());
    let result = trimmed_mean_u(&data, 0.25, &mut [0.0; 4])?;
    assert_eq!(result.value, 3.0);
    Ok(())
}

// Given the ratio of means page, when its block runs, then its assertions pass.
#[test]
fn ratio_of_means_block_1() -> Result<(), ricemath_descriptive_stats::Error> {
    use ricemath_descriptive_stats::{RatioKind, Variances, ratio_of_means};
    let treated = [12.1_f64, 13.4, 11.8, 12.9, 13.1, 12.5];
    let control = [6.1_f64, 5.8, 6.4, 6.0, 5.7, 6.2];
    let r = ratio_of_means(&treated, &control, Variances::Pooled, 0.95)?;
    assert!(matches!(r.kind, RatioKind::Bounded { .. }));
    println!("ratio {:.4}", r.ratio);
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

// ---- generated README example tests

// Given the README example quick_start_result, when it runs, then it prints the README result.
#[rustfmt::skip]
#[test]
fn readme_quick_start_result() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{
        Bias,
        QuantileType,
        mean,
        median,
        quantile,
        variance,
    };

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [4.0_f64, 1.0, 3.0, 2.0];
        let average = mean(&data)?;
        let sample_variance = variance(&data, Bias::Corrected)?;
        let center = median(&mut data)?;
        let upper_quartile = quantile(
            &mut data,
            0.75,
            QuantileType::Type7,
        )?;
        println!("mean = {average}");
        println!("variance = {sample_variance}");
        println!("median = {center}");
        println!("upper quartile = {upper_quartile}");
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("## Quick start\n", 0, &printed);
}

// Given the README example quick_start_error, when it runs, then it prints the README result.
#[test]
fn readme_quick_start_error() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::mean;

    fn main() {
        let data = [1.0_f64, f64::NAN, 3.0];
        match mean(&data) {
            Ok(value) => println!("mean = {value}"),
            Err(error) => println!("error: {error}"),
        }
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("## Quick start\n", 1, &printed);
}

// Given the README example sort_values, when it runs, then it prints the README result.
#[test]
fn readme_example_sort_values() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::sort_values;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [3.0_f64, 1.0, 2.0];
        sort_values(&mut data)?;
        println!("{data:?}");
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `sort_values`\n", 0, &printed);
}

// Given the README example median, when it runs, then it prints the README result.
#[test]
fn readme_example_median() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::median;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [4.0_f64, 1.0, 3.0, 2.0];
        println!("{}", median(&mut data)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `median`\n", 0, &printed);
}

// Given the README example rank, when it runs, then it prints the README result.
#[test]
fn readme_example_rank() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{TieMethod, rank};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [10.0_f64, 20.0, 10.0, 30.0];
        let mut order = [0_usize; 4];
        let mut out = [0.0_f64; 4];
        rank(&data, TieMethod::Average, &mut order, &mut out)?;
        println!("{out:?}");
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `rank`\n", 0, &printed);
}

// Given the README example quantile, when it runs, then it prints the README result.
#[test]
fn readme_example_quantile() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{QuantileType, quantile};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [4.0_f64, 1.0, 3.0, 2.0];
        println!("{}", quantile(&mut data, 0.75, QuantileType::Type7)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `quantile`\n", 0, &printed);
}

// Given the README example quantile_sorted, when it runs, then it prints the README result.
#[rustfmt::skip]
#[test]
fn readme_example_quantile_sorted() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{QuantileType, quantile_sorted};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let sorted = [1.0_f64, 2.0, 3.0, 4.0];
        println!(
            "{}",
            quantile_sorted(&sorted, 0.25, QuantileType::Type7)?
        );
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `quantile_sorted`\n", 0, &printed);
}

// Given the README example iqr, when it runs, then it prints the README result.
#[test]
fn readme_example_iqr() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{QuantileType, iqr};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [4.0_f64, 1.0, 3.0, 2.0];
        println!("{}", iqr(&mut data, QuantileType::Type7)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `iqr`\n", 0, &printed);
}

// Given the README example weighted_quantile, when it runs, then it prints the README result.
#[test]
fn readme_example_weighted_quantile() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::weighted_quantile;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [1.0_f64, 2.0, 3.0, 4.0];
        let mut weights = [1.0_f64, 1.0, 1.0, 5.0];
        println!("{}", weighted_quantile(&mut data, &mut weights, 0.5)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `weighted_quantile`\n", 0, &printed);
}

// Given the README example weighted_quantile_sorted, when it runs, then it prints the README result.
#[test]
fn readme_example_weighted_quantile_sorted() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::weighted_quantile_sorted;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let sorted = [1.0_f64, 2.0, 3.0, 4.0];
        let weights = [1.0_f64, 1.0, 1.0, 5.0];
        println!("{}", weighted_quantile_sorted(&sorted, &weights, 0.5)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `weighted_quantile_sorted`\n", 0, &printed);
}

// Given the README example weighted_median, when it runs, then it prints the README result.
#[test]
fn readme_example_weighted_median() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::weighted_median;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [1.0_f64, 2.0, 3.0, 4.0];
        let mut weights = [1.0_f64, 1.0, 1.0, 5.0];
        println!("{}", weighted_median(&mut data, &mut weights)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `weighted_median`\n", 0, &printed);
}

// Given the README example mean, when it runs, then it prints the README result.
#[test]
fn readme_example_mean() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::mean;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [4.0_f64, 1.0, 3.0, 2.0];
        println!("{}", mean(&data)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `mean`\n", 0, &printed);
}

// Given the README example variance, when it runs, then it prints the README result.
#[test]
fn readme_example_variance() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{Bias, variance};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [4.0_f64, 1.0, 3.0, 2.0];
        println!("{}", variance(&data, Bias::Corrected)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `variance`\n", 0, &printed);
}

// Given the README example skewness, when it runs, then it prints the README result.
#[test]
fn readme_example_skewness() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{Bias, skewness};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [1.0_f64, 2.0, 3.0, 10.0];
        println!("{}", skewness(&data, Bias::Biased)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `skewness`\n", 0, &printed);
}

// Given the README example kurtosis, when it runs, then it prints the README result.
#[test]
fn readme_example_kurtosis() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{Bias, kurtosis};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];
        println!("{}", kurtosis(&data, Bias::Biased)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `kurtosis`\n", 0, &printed);
}

// Given the README example weighted_mean, when it runs, then it prints the README result.
#[test]
fn readme_example_weighted_mean() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::weighted_mean;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [4.0_f64, 1.0, 3.0, 2.0];
        let weights = [1.0_f64, 1.0, 1.0, 5.0];
        println!("{}", weighted_mean(&data, &weights)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `weighted_mean`\n", 0, &printed);
}

// Given the README example weighted_variance, when it runs, then it prints the README result.
#[test]
fn readme_example_weighted_variance() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::weighted_variance;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [4.0_f64, 1.0, 3.0, 2.0];
        let weights = [1.0_f64, 1.0, 1.0, 5.0];
        println!("{}", weighted_variance(&data, &weights)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `weighted_variance`\n", 0, &printed);
}

// Given the README example weighted_variance_frequency, when it runs, then it prints the README result.
#[test]
fn readme_example_weighted_variance_frequency() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::weighted_variance_frequency;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [4.0_f64, 1.0, 3.0, 2.0];
        let weights = [1.0_f64, 2.0, 2.0, 3.0];
        println!("{}", weighted_variance_frequency(&data, &weights)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `weighted_variance_frequency`\n", 0, &printed);
}

// Given the README example weighted_variance_reliability, when it runs, then it prints the README result.
#[test]
fn readme_example_weighted_variance_reliability() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::weighted_variance_reliability;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [4.0_f64, 1.0, 3.0, 2.0];
        let weights = [1.0_f64, 2.0, 2.0, 3.0];
        println!("{}", weighted_variance_reliability(&data, &weights)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `weighted_variance_reliability`\n", 0, &printed);
}

// Given the README example trimmed_mean, when it runs, then it prints the README result.
#[test]
fn readme_example_trimmed_mean() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::trimmed_mean;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
        println!("{}", trimmed_mean(&mut data, 0.2)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `trimmed_mean`\n", 0, &printed);
}

// Given the README example winsorized_mean, when it runs, then it prints the README result.
#[test]
fn readme_example_winsorized_mean() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::winsorized_mean;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
        println!("{}", winsorized_mean(&mut data, 0.2)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `winsorized_mean`\n", 0, &printed);
}

// Given the README example hodges_lehmann, when it runs, then it prints the README result.
#[test]
fn readme_example_hodges_lehmann() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::hodges_lehmann;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [4.0_f64, 1.0, 3.0, 2.0];
        let mut scratch = [0.0_f64; 10];
        println!("{}", hodges_lehmann(&data, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `hodges_lehmann`\n", 0, &printed);
}

// Given the README example hodges_lehmann_shift, when it runs, then it prints the README result.
#[test]
fn readme_example_hodges_lehmann_shift() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::hodges_lehmann_shift;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [5.0_f64, 6.0, 7.0];
        let y = [1.0_f64, 2.0, 4.0];
        let mut scratch = [0.0_f64; 9];
        println!("{}", hodges_lehmann_shift(&x, &y, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `hodges_lehmann_shift`\n", 0, &printed);
}

// Given the README example mad, when it runs, then it prints the README result.
#[test]
fn readme_example_mad() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::mad;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
        let mut scratch = [0.0_f64; 5];
        println!("{}", mad(&mut data, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `mad`\n", 0, &printed);
}

// Given the README example mad_normal, when it runs, then it prints the README result.
#[test]
fn readme_example_mad_normal() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::mad_normal;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
        let mut scratch = [0.0_f64; 5];
        println!("{}", mad_normal(&mut data, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `mad_normal`\n", 0, &printed);
}

// Given the README example sn, when it runs, then it prints the README result.
#[test]
fn readme_example_sn() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::sn;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
        let mut scratch = [0.0_f64; 10];
        println!("{}", sn(&data, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `sn`\n", 0, &printed);
}

// Given the README example qn, when it runs, then it prints the README result.
#[test]
fn readme_example_qn() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::qn;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
        let mut scratch = [0.0_f64; 10];
        println!("{}", qn(&data, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `qn`\n", 0, &printed);
}

// Given the README example mann_whitney, when it runs, then it prints the README result.
#[test]
fn readme_example_mann_whitney() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{Alternative, Method, mann_whitney};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [1.1_f64, 2.3, 3.2];
        let y = [4.5_f64, 5.1, 6.7, 7.2];
        let mut scratch = [0.0_f64; 12];
        let result = mann_whitney(
            &x,
            &y,
            Alternative::TwoSided,
            Method::Exact,
            false,
            &mut scratch,
        )?;
        println!("U = {}", result.statistic);
        println!("p-value = {}", result.p_value);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `mann_whitney`\n", 0, &printed);
}

// Given the README example wilcoxon, when it runs, then it prints the README result.
#[rustfmt::skip]
#[test]
fn readme_example_wilcoxon() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{
        Alternative,
        Method,
        ZeroMethod,
        wilcoxon,
    };

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let differences = [1.5_f64, -0.5, 2.5, 3.0, -1.0, 4.0];
        let mut scratch = [0.0_f64; 16];
        let result = wilcoxon(
            &differences,
            ZeroMethod::Wilcox,
            Alternative::TwoSided,
            Method::Exact,
            false,
            &mut scratch,
        )?;
        println!("T+ = {}", result.statistic);
        println!("p-value = {}", result.p_value);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `wilcoxon`\n", 0, &printed);
}

// Given the README example fisher_exact, when it runs, then it prints the README result.
#[test]
fn readme_example_fisher_exact() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{Alternative, fisher_exact};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let table = [[3_u64, 1], [1, 3]];
        let result = fisher_exact::<f64>(table, Alternative::TwoSided)?;
        println!("odds ratio = {}", result.statistic);
        println!("p-value = {}", result.p_value);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `fisher_exact`\n", 0, &printed);
}

// Given the README example fisher_conditional_odds_ratio, when it runs, then it prints the README result.
#[test]
fn readme_example_fisher_conditional_odds_ratio() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::fisher_conditional_odds_ratio;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let table = [[3_u64, 1], [1, 3]];
        println!("{}", fisher_conditional_odds_ratio::<f64>(table)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `fisher_conditional_odds_ratio`\n", 0, &printed);
}

// Given the README example fisher_odds_ratio_interval, when it runs, then it prints the README result.
#[rustfmt::skip]
#[test]
fn readme_example_fisher_odds_ratio_interval() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{
        Alternative,
        fisher_odds_ratio_interval,
    };

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let table = [[3_u64, 1], [1, 3]];
        let (lower, upper) = fisher_odds_ratio_interval::<f64>(
            table,
            0.95,
            Alternative::TwoSided,
        )?;
        println!("lower = {lower}");
        println!("upper = {upper}");
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `fisher_odds_ratio_interval`\n", 0, &printed);
}

// Given the README example pearson, when it runs, then it prints the README result.
#[test]
fn readme_example_pearson() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::pearson;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
        println!("{}", pearson(&x, &y)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `pearson`\n", 0, &printed);
}

// Given the README example spearman, when it runs, then it prints the README result.
#[test]
fn readme_example_spearman() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::spearman;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
        let mut scratch = [0.0_f64; 15];
        println!("{}", spearman(&x, &y, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `spearman`\n", 0, &printed);
}

// Given the README example kendall_tau_b, when it runs, then it prints the README result.
#[test]
fn readme_example_kendall_tau_b() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::kendall_tau_b;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
        println!("{}", kendall_tau_b(&x, &y)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `kendall_tau_b`\n", 0, &printed);
}

// Given the README example kendall_tau_b_merge, when it runs, then it prints the README result.
#[test]
fn readme_example_kendall_tau_b_merge() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::kendall_tau_b_merge;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
        let mut scratch = [0.0_f64; 15];
        println!("{}", kendall_tau_b_merge(&x, &y, &mut scratch)?);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `kendall_tau_b_merge`\n", 0, &printed);
}

// Given the README example pearson_test, when it runs, then it prints the README result.
#[test]
fn readme_example_pearson_test() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{Alternative, pearson_test};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
        let result = pearson_test(&x, &y, Alternative::TwoSided)?;
        println!("r = {}", result.statistic);
        println!("p-value = {}", result.p_value);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `pearson_test`\n", 0, &printed);
}

// Given the README example spearman_test, when it runs, then it prints the README result.
#[rustfmt::skip]
#[test]
fn readme_example_spearman_test() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::{Alternative, spearman_test};

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
        let mut scratch = [0.0_f64; 15];
        let result = spearman_test(
            &x,
            &y,
            Alternative::TwoSided,
            &mut scratch,
        )?;
        println!("rho = {}", result.statistic);
        println!("p-value = {}", result.p_value);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `spearman_test`\n", 0, &printed);
}

// Given the README example from_number, when it runs, then it prints the README result.
#[test]
fn readme_example_from_number() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::QuantileType;

    fn main() {
        println!("{:?}", QuantileType::from_number(7));
        println!("{:?}", QuantileType::from_number(10));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `from_number`\n", 0, &printed);
}

// Given the README example number, when it runs, then it prints the README result.
#[test]
fn readme_example_number() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::QuantileType;

    fn main() {
        println!("{}", QuantileType::Type7.number());
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `number`\n", 0, &printed);
}

// Given the README example from_f64, when it runs, then it prints the README result.
#[test]
fn readme_example_from_f64() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", <f32 as Float>::from_f64(0.1));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `from_f64`\n", 0, &printed);
}

// Given the README example to_f64, when it runs, then it prints the README result.
#[test]
fn readme_example_to_f64() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::to_f64(0.5_f32));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `to_f64`\n", 0, &printed);
}

// Given the README example abs, when it runs, then it prints the README result.
#[test]
fn readme_example_abs() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::abs(-2.5_f64));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `abs`\n", 0, &printed);
}

// Given the README example min, when it runs, then it prints the README result.
#[test]
fn readme_example_min() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::min(2.0_f64, 3.0));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `min`\n", 0, &printed);
}

// Given the README example max, when it runs, then it prints the README result.
#[test]
fn readme_example_max() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::max(2.0_f64, 3.0));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `max`\n", 0, &printed);
}

// Given the README example floor, when it runs, then it prints the README result.
#[test]
fn readme_example_floor() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::floor(2.7_f64));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `floor`\n", 0, &printed);
}

// Given the README example mul_add, when it runs, then it prints the README result.
#[test]
fn readme_example_mul_add() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::mul_add(2.0_f64, 3.0, 4.0));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `mul_add`\n", 0, &printed);
}

// Given the README example sqrt, when it runs, then it prints the README result.
#[test]
fn readme_example_sqrt() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::sqrt(9.0_f64));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `sqrt`\n", 0, &printed);
}

// Given the README example exp, when it runs, then it prints the README result.
#[test]
fn readme_example_exp() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::exp(1.0_f64));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `exp`\n", 0, &printed);
}

// Given the README example ln, when it runs, then it prints the README result.
#[test]
fn readme_example_ln() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::ln(10.0_f64));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `ln`\n", 0, &printed);
}

// Given the README example ln_gamma, when it runs, then it prints the README result.
#[test]
fn readme_example_ln_gamma() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::ln_gamma(5.0_f64));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `ln_gamma`\n", 0, &printed);
}

// Given the README example erfc, when it runs, then it prints the README result.
#[test]
fn readme_example_erfc() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::erfc(1.0_f64));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `erfc`\n", 0, &printed);
}

// Given the README example total_cmp, when it runs, then it prints the README result.
#[test]
fn readme_example_total_cmp() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{:?}", Float::total_cmp(&1.0_f64, &2.0));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `total_cmp`\n", 0, &printed);
}

// Given the README example is_nan, when it runs, then it prints the README result.
#[test]
fn readme_example_is_nan() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::is_nan(f64::NAN));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `is_nan`\n", 0, &printed);
}

// Given the README example is_finite, when it runs, then it prints the README result.
#[test]
fn readme_example_is_finite() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::Float;

    fn main() {
        println!("{}", Float::is_finite(f64::INFINITY));
    }
    assert!({
        main();
        true
    });
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `is_finite`\n", 0, &printed);
}

// Given the README example anova_one_way, when it runs, then it prints the README result.
#[rustfmt::skip]
#[test]
fn readme_example_anova_one_way() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::anova_one_way;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let r = anova_one_way(&[&[1.0_f64, 2.0, 3.0][..], &[2.0, 3.0, 4.0], &[7.0, 8.0, 9.0]])?;
        println!("F = {}, p-value = {:.6}", r.f, r.p_value);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `anova_one_way`\n", 0, &printed);
}

// Given the README example anova_one_way_from_summary, when it runs, then it prints the README result.
#[test]
fn readme_example_anova_one_way_from_summary() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::anova_one_way_from_summary;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let r = anova_one_way_from_summary(&[3, 3], &[2.0_f64, 5.0], &[1.0, 1.0])?;
        println!("F = {}", r.f);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `anova_one_way_from_summary`\n", 0, &printed);
}

// Given the README example kruskal_wallis, when it runs, then it prints the README result.
#[test]
fn readme_example_kruskal_wallis() {
    static PRINTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    macro_rules! println {
        ($($arg:tt)*) => {{
            use core::fmt::Write as _;
            if let Ok(mut printed) = PRINTED.lock() {
                let _ = writeln!(printed, $($arg)*);
            }
        }};
    }
    use ricemath_descriptive_stats::kruskal_wallis;

    fn main() -> Result<(), ricemath_descriptive_stats::Error> {
        let groups: [&[f64]; 3] = [&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], &[7.0, 8.0, 9.0]];
        let r = kruskal_wallis(&groups, &mut [0.0; 18], &mut [0; 9])?;
        println!("H = {}, p-value = {:.6}", r.h, r.p_value);
        Ok(())
    }
    assert!(main().is_ok());
    let printed = PRINTED.lock().map(|text| text.clone()).unwrap_or_default();
    check_example("### `kruskal_wallis`\n", 0, &printed);
}
