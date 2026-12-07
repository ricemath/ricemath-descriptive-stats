//! Every public statistics function is callable through the crate root.
use ricemath_descriptive_stats::{
    Alternative, Bias, Error, Method, QuantileType, TieMethod, ZeroMethod,
};

#[test]
fn all_functions_at_crate_root() -> Result<(), Error> {
    let mut x = [1.0_f64, 2.0, 3.0, 4.0];
    let y = [5.0, 6.0, 7.0, 8.0];
    let mut scratch = [0.0; 64];
    ricemath_descriptive_stats::sort_values(&mut x)?;
    ricemath_descriptive_stats::median(&mut x)?;
    ricemath_descriptive_stats::rank(&x, TieMethod::Average, &mut [0; 4], &mut [0.0; 4])?;
    ricemath_descriptive_stats::quantile(&mut x, 0.5, QuantileType::Type7)?;
    ricemath_descriptive_stats::quantile_sorted(&x, 0.5, QuantileType::Type7)?;
    ricemath_descriptive_stats::iqr(&mut x, QuantileType::Type7)?;
    ricemath_descriptive_stats::mean(&x)?;
    ricemath_descriptive_stats::variance(&x, Bias::Corrected)?;
    ricemath_descriptive_stats::skewness(&x, Bias::Corrected)?;
    ricemath_descriptive_stats::kurtosis(&x, Bias::Corrected)?;
    ricemath_descriptive_stats::weighted_mean(&x, &y)?;
    ricemath_descriptive_stats::weighted_variance(&x, &y)?;
    ricemath_descriptive_stats::trimmed_mean(&mut x, 0.1)?;
    ricemath_descriptive_stats::winsorized_mean(&mut x, 0.1)?;
    ricemath_descriptive_stats::hodges_lehmann(&x, &mut scratch)?;
    ricemath_descriptive_stats::mad(&mut x, &mut scratch)?;
    ricemath_descriptive_stats::mad_normal(&mut x, &mut scratch)?;
    ricemath_descriptive_stats::sn(&x, &mut scratch)?;
    ricemath_descriptive_stats::qn(&x, &mut scratch)?;
    ricemath_descriptive_stats::mann_whitney(
        &x,
        &y,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    ricemath_descriptive_stats::wilcoxon(
        &x,
        ZeroMethod::Wilcox,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    ricemath_descriptive_stats::fisher_exact::<f64>([[1, 2], [3, 4]], Alternative::TwoSided)?;
    ricemath_descriptive_stats::pearson(&x, &y)?;
    ricemath_descriptive_stats::spearman(&x, &y, &mut scratch)?;
    ricemath_descriptive_stats::kendall_tau_b(&x, &y)?;
    ricemath_descriptive_stats::kendall_tau_b_merge(&x, &y, &mut scratch)?;
    ricemath_descriptive_stats::pearson_test(&x, &y, Alternative::TwoSided)?;
    ricemath_descriptive_stats::spearman_test(&x, &y, Alternative::TwoSided, &mut scratch)?;
    ricemath_descriptive_stats::fisher_conditional_odds_ratio::<f64>([[1, 2], [3, 4]])?;
    ricemath_descriptive_stats::fisher_odds_ratio_interval(
        [[1, 2], [3, 4]],
        0.95_f64,
        Alternative::TwoSided,
    )?;
    ricemath_descriptive_stats::hodges_lehmann_shift(&x, &y, &mut scratch)?;
    ricemath_descriptive_stats::weighted_variance_frequency(&x, &y)?;
    ricemath_descriptive_stats::weighted_variance_reliability(&x, &y)?;
    let mut w = y;
    ricemath_descriptive_stats::weighted_quantile(&mut x, &mut w, 0.5)?;
    ricemath_descriptive_stats::weighted_quantile_sorted(&x, &w, 0.5)?;
    ricemath_descriptive_stats::weighted_median(&mut x, &mut w)?;
    Ok(())
}
