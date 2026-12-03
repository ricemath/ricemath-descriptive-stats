//! Numbered WebAssembly statistics ABI.
use ricemath_stats::{Float, Alternative, Bias, Method, QuantileType, TieMethod, ZeroMethod};
fn call<T: Float>(_: u32, _: &[f64], _: &mut Vec<f64>) -> Result<(), ()> { Err(()) }
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn parity<T: Float>() {
        macro_rules! check { ($id:expr, $args:expr, $direct:expr) => {{
            let mut x = [1.25, 2.5, 4.75, 8.125].map(T::from_f64); let mut y = [1.0, 3.0, 6.0, 7.0].map(T::from_f64);
            let direct: fn(&mut [T], &mut [T], &mut [T], &mut [usize], &mut [T], [[u64; 2]; 2]) -> Vec<f64> = $direct;
            let expected = direct(&mut x, &mut y, &mut [T::ZERO; 64], &mut [0; 4], &mut [T::ZERO; 4], [[1, 2], [3, 4]]);
            let mut actual = vec![99.0]; call::<T>($id, &$args, &mut actual).unwrap();
            assert_eq!(actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "function {}", $id);
        }}; }
        check!(0, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 2.0], |x, y, _scratch, _order, _ranks, _table| { let r = ricemath_stats::correlation::pearson_test::<T>(x, y, Alternative::Greater).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(1, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 2.0], |x, y, scratch, _order, _ranks, _table| { let r = ricemath_stats::correlation::spearman_test::<T>(x, y, Alternative::Greater, scratch).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(2, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::correlation::pearson::<T>(x, y).unwrap().to_f64()]);
        check!(3, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, scratch, _order, _ranks, _table| vec![ricemath_stats::correlation::spearman::<T>(x, y, scratch).unwrap().to_f64()]);
        check!(4, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::correlation::kendall_tau_b::<T>(x, y).unwrap().to_f64()]);
        check!(5, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, scratch, _order, _ranks, _table| vec![ricemath_stats::correlation::kendall_tau_b_merge::<T>(x, y, scratch).unwrap().to_f64()]);
        check!(6, [1, 2, 3, 4].map(f64::from_bits).to_vec() .into_iter().chain([2.0]).collect::<Vec<_>>(), |_x, _y, _scratch, _order, _ranks, table| { let r = ricemath_stats::fisher::fisher_exact::<T>(table, Alternative::Greater).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(7, [1, 2, 3, 4].map(f64::from_bits).to_vec(), |_x, _y, _scratch, _order, _ranks, table| vec![ricemath_stats::fisher::fisher_conditional_odds_ratio::<T>(table).unwrap().to_f64()]);
        check!(8, [1, 2, 3, 4].map(f64::from_bits).to_vec() .into_iter().chain([0.9, 0.0]).collect::<Vec<_>>(), |_x, _y, _scratch, _order, _ranks, table| { let (a, b) = ricemath_stats::fisher::fisher_odds_ratio_interval::<T>(table, T::from_f64(0.9), Alternative::TwoSided).unwrap(); vec![a.to_f64(), b.to_f64()] });
        check!(9, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 2.0, 1.0, 1.0], |x, y, scratch, _order, _ranks, _table| { let r = ricemath_stats::mann_whitney::mann_whitney::<T>(x, y, Alternative::Greater, Method::Asymptotic, true, scratch).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
        check!(10, [1.25, 2.5, 4.75, 8.125], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::mean::<T>(x).unwrap().to_f64()]);
        check!(11, [1.25, 2.5, 4.75, 8.125, 1.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::variance::<T>(x, Bias::Corrected).unwrap().to_f64()]);
        check!(12, [1.25, 2.5, 4.75, 8.125, 1.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::skewness::<T>(x, Bias::Corrected).unwrap().to_f64()]);
        check!(13, [1.25, 2.5, 4.75, 8.125, 1.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::kurtosis::<T>(x, Bias::Corrected).unwrap().to_f64()]);
        check!(14, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::weighted_mean::<T>(x, y).unwrap().to_f64()]);
        check!(15, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::weighted_variance::<T>(x, y).unwrap().to_f64()]);
        check!(16, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::weighted_variance_frequency::<T>(x, y).unwrap().to_f64()]);
        check!(17, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::moments::weighted_variance_reliability::<T>(x, y).unwrap().to_f64()]);
        check!(18, [1.25, 2.5, 4.75, 8.125], |x, _y, _scratch, _order, _ranks, _table| { ricemath_stats::order::sort_values::<T>(&mut *x).unwrap(); x.iter().map(|v| v.to_f64()).collect() });
        check!(19, [1.25, 2.5, 4.75, 8.125], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::order::median::<T>(x).unwrap().to_f64()]);
        check!(20, [1.25, 2.5, 4.75, 8.125, 3.0], |x, _y, _scratch, order, ranks, _table| { ricemath_stats::order::rank::<T>(x, TieMethod::Dense, order, &mut *ranks).unwrap(); ranks.iter().map(|v| v.to_f64()).collect() });
        check!(21, [1.25, 2.5, 4.75, 8.125, 0.2], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::location::trimmed_mean::<T>(x, T::from_f64(0.2)).unwrap().to_f64()]);
        check!(22, [1.25, 2.5, 4.75, 8.125, 0.2], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::location::winsorized_mean::<T>(x, T::from_f64(0.2)).unwrap().to_f64()]);
        check!(23, [1.25, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_stats::location::hodges_lehmann::<T>(x, scratch).unwrap().to_f64()]);
        check!(24, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0], |x, y, scratch, _order, _ranks, _table| vec![ricemath_stats::location::hodges_lehmann_shift::<T>(x, y, scratch).unwrap().to_f64()]);
        check!(25, [1.25, 2.5, 4.75, 8.125, 0.4, 6.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::quantile::quantile::<T>(x, T::from_f64(0.4), QuantileType::Type7).unwrap().to_f64()]);
        check!(26, [1.25, 2.5, 4.75, 8.125, 0.4, 6.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::quantile::quantile_sorted::<T>(x, T::from_f64(0.4), QuantileType::Type7).unwrap().to_f64()]);
        check!(27, [1.25, 2.5, 4.75, 8.125, 6.0], |x, _y, _scratch, _order, _ranks, _table| vec![ricemath_stats::quantile::iqr::<T>(x, QuantileType::Type7).unwrap().to_f64()]);
        check!(28, [1.25, 2.5, 4.75, 8.125, 0.4], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::quantile::weighted_quantile::<T>(x, y, T::from_f64(0.4)).unwrap().to_f64()]);
        check!(29, [4.0, 1.25, 2.5, 4.75, 8.125, 1.0, 3.0, 6.0, 7.0, 0.4], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::quantile::weighted_quantile_sorted::<T>(x, y, T::from_f64(0.4)).unwrap().to_f64()]);
        check!(30, [1.25, 2.5, 4.75, 8.125], |x, y, _scratch, _order, _ranks, _table| vec![ricemath_stats::quantile::weighted_median::<T>(x, y).unwrap().to_f64()]);
        check!(31, [1.25, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_stats::scale::mad::<T>(x, scratch).unwrap().to_f64()]);
        check!(32, [1.25, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_stats::scale::mad_normal::<T>(x, scratch).unwrap().to_f64()]);
        check!(33, [1.25, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_stats::scale::sn::<T>(x, scratch).unwrap().to_f64()]);
        check!(34, [1.25, 2.5, 4.75, 8.125], |x, _y, scratch, _order, _ranks, _table| vec![ricemath_stats::scale::qn::<T>(x, scratch).unwrap().to_f64()]);
        check!(35, [1.25, 2.5, 4.75, 8.125, 1.0, 2.0, 1.0, 1.0], |x, _y, scratch, _order, _ranks, _table| { let r = ricemath_stats::wilcoxon::wilcoxon::<T>(x, ZeroMethod::Pratt, Alternative::Greater, Method::Asymptotic, true, scratch).unwrap(); vec![r.statistic.to_f64(), r.p_value.to_f64()] });
    }
    #[test] fn core_bits_f64() { parity::<f64>(); }
    #[test] fn core_bits_f32() { parity::<f32>(); }
}
