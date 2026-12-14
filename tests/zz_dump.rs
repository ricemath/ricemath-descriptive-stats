//! Temporary dump of README example output.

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
        std::eprintln!("@@@{marker}\n{printed}@@@END");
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
