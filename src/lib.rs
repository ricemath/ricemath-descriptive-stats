//! Statistics for `f32` and `f64` that the distribution crates do not cover: the nine sample
//! quantile types of Hyndman and Fan, moments with stable sums, robust location and scale
//! estimators, ranks with ties, rank tests with exact null distributions (Mann-Whitney,
//! Wilcoxon signed-rank), Fisher's exact test for 2x2 tables, and the correlation
//! coefficients of Pearson, Spearman and Kendall (tau-b).
//!
//! The crate does not allocate. A function that sorts sorts the caller's slice in place and
//! says so in its doc; a function that needs room takes a caller slice for it (`scratch`,
//! `order`, `out`) and says how long it must be. The NaN policy: a NaN or an infinite value
//! in the data is an [`Error::InvalidInput`], never a silent sort order. Every function
//! returns a value or an [`Error`]. The functions are generic over the sealed trait
//! [`Float`].
//!
//! The crate is unit-neutral: a location or scale result is in the unit of the data; a
//! moment ratio, a rank, a correlation and a p-value have no unit.
//!
//! All 36 statistics functions are available at the crate root and through their modules,
//! for example `ricemath_descriptive_stats::median` and `ricemath_descriptive_stats::order::median`.
//! `PLAN.md` in the repository describes the scope and validation routes.
//!
//! The crate is `no_std` without the default feature `std`. All transcendental math goes
//! through `libm`, so results are the same bits on every platform.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_descriptive_stats::{TieMethod, median, rank};
//! let mut data = [3.0_f64, 1.0, 4.0, 1.0, 5.0];
//! let ranks = {
//!     let (mut order, mut out) = ([0_usize; 5], [0.0_f64; 5]);
//!     rank(&data, TieMethod::Average, &mut order, &mut out).unwrap();
//!     out
//! };
//! assert_eq!(ranks, [3.0, 1.5, 4.0, 1.5, 5.0]);
//! // median sorts the slice in place.
//! assert_eq!(median(&mut data).unwrap(), 3.0);
//! assert_eq!(data, [1.0, 1.0, 3.0, 4.0, 5.0]);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;
mod support;
mod types;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

mod generated {
    pub(crate) mod consts;
}

pub mod anova;
pub mod autocorr;
pub mod batch;
pub mod categorical;
pub mod censored;
pub mod correlation;
pub mod ecdf_tests;
pub mod fisher;
pub mod histogram;
pub mod location;
pub mod mann_whitney;
pub mod moments;
pub mod order;
pub mod p_adjust;
pub mod quantile;
pub mod ratio;
pub mod regression;
pub mod scale;
pub mod streaming;
pub mod t_tests;
pub mod variance_tests;
pub mod whole_task;
pub mod wilcoxon;

pub use error::Error;
pub use float::Float;
pub use generated::consts::{MAD_NORMAL, QN_NORMAL, SN_NORMAL};
pub use number::{ExactNumber, Fraction};
pub use types::{Alternative, Bias, Method, QuantileType, TestResult, TieMethod, ZeroMethod};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use anova::anova_one_way_from_summary_ratio;
pub use anova::{anova_one_way, anova_one_way_from_summary, kruskal_wallis};
pub use categorical::CategoricalTest;
pub use categorical::{chi_square_gof, chi_square_gof_uniform, chi_square_independence};
pub use categorical::{chi_square_gof_ratio, g_test_gof_ratio};
pub use categorical::{cramers_v, expected_counts, g_test_gof, g_test_independence};
pub use categorical::{mcnemar, phi_coefficient};
pub use censored::CensoredWeight;
pub use censored::Censoring;
pub use censored::logrank_test_ratio;
pub use censored::{generalized_kendall, kaplan_meier, kaplan_meier_at, kaplan_meier_interval};
pub use censored::{generalized_kendall_ratio, kaplan_meier_at_ratio, kaplan_meier_interval_ratio};
pub use censored::{kaplan_meier_mean, kaplan_meier_quantile, logrank_test};
pub use censored::{kaplan_meier_mean_ratio, kaplan_meier_quantile_ratio, kaplan_meier_ratio};
pub use correlation::{kendall_tau_b, pearson, spearman};
pub use correlation::{kendall_tau_b_merge, pearson_test, spearman_test};
pub use correlation::{kendall_tau_b_merge_ratio, kendall_tau_b_ratio, pearson_ratio};
pub use correlation::{pearson_test_ratio, spearman_ratio, spearman_test_ratio};
pub use fisher::fisher_odds_ratio_interval_ratio;
pub use fisher::{fisher_conditional_odds_ratio, fisher_exact, fisher_odds_ratio_interval};
pub use location::winsorized_mean_ratio;
pub use location::{hodges_lehmann, hodges_lehmann_shift, trimmed_mean, winsorized_mean};
pub use location::{hodges_lehmann_ratio, hodges_lehmann_shift_ratio, trimmed_mean_ratio};
pub use mann_whitney::mann_whitney;
pub use mann_whitney::mann_whitney_ratio;
pub use moments::{kurtosis, mean, skewness, variance, weighted_mean, weighted_variance};
pub use moments::{kurtosis_ratio, mean_ratio, skewness_ratio, variance_ratio};
pub use moments::{weighted_mean_ratio, weighted_variance_frequency_ratio};
pub use moments::{weighted_variance_frequency, weighted_variance_reliability};
pub use moments::{weighted_variance_ratio, weighted_variance_reliability_ratio};
pub use order::rank_ratio;
pub use order::{median, rank, sort_values};
pub use p_adjust::AdjustMethod;
pub use p_adjust::{p_adjust, reject};
pub use p_adjust::{p_adjust_ratio, reject_ratio};
pub use quantile::weighted_quantile_sorted_ratio;
pub use quantile::{iqr, quantile, quantile_sorted};
pub use quantile::{quantile_ratio, quantile_sorted_ratio, weighted_quantile_ratio};
pub use quantile::{weighted_median, weighted_quantile, weighted_quantile_sorted};
pub use ratio::RatioKind;
pub use ratio::RatioResult;
pub use ratio::{ratio_of_means, ratio_of_means_from_summary, ratio_of_means_paired};
pub use scale::{mad, mad_normal, qn, sn};
pub use scale::{qn_ratio, sn_ratio};
pub use t_tests::TTestResult;
pub use t_tests::Variances;
pub use t_tests::{cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary};
pub use t_tests::{t_test_paired, t_test_two_sample, t_test_two_sample_from_summary};
pub use variance_tests::{bartlett, bartlett_from_summary, brown_forsythe};
pub use variance_tests::{f_test_variances, levene};
pub use wilcoxon::wilcoxon;

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
