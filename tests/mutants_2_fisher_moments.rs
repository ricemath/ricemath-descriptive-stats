//! Tests that pin results which a wrong sign, operator or comparison would change in the
//! fisher, moments, quantile, `mann_whitney` and location modules.

use ricemath_descriptive_stats::fisher::{fisher_conditional_odds_ratio, fisher_exact};
use ricemath_descriptive_stats::location::{trimmed_mean, winsorized_mean};
use ricemath_descriptive_stats::mann_whitney::mann_whitney;
use ricemath_descriptive_stats::moments::{mean, variance, weighted_mean};
use ricemath_descriptive_stats::quantile::quantile_sorted;
use ricemath_descriptive_stats::{Alternative, Bias, Error, Method, QuantileType};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-13 * b.abs()
}

// A mean in f32 whose exact value (1000000.125) is only reached through the correction pass:
// the rounded sum is off by one spacing, so a wrong sign on the correction is seen.
fn offset_mean() -> [f32; 3] {
    [1_000_000.0, 1_000_000.0, 1_000_000.0 + 0.375]
}

fn offset(k: f32) -> f32 {
    1_000_000.0 + k
}

#[test]
fn mean_correction_pass_adds_the_residual() {
    assert_eq!(mean(&offset_mean()), Ok(offset(0.125)));
}

#[test]
fn weighted_mean_correction_pass_and_products() {
    assert_eq!(
        weighted_mean(&offset_mean(), &[1.0_f32, 1.0, 1.0]),
        Ok(offset(0.125))
    );
    assert_eq!(weighted_mean(&[1.0_f64, 3.0], &[1.0, 3.0]), Ok(2.5));
    assert_eq!(weighted_mean(&[2.0_f64, 4.0], &[3.0, 1.0]), Ok(2.5));
}

fn lcg(state: &mut u64) -> u32 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    u32::try_from(*state >> 40).unwrap_or(0)
}

#[test]
fn location_means_are_correctly_rounded_f32() {
    let mut state = 12345_u64;
    for _ in 0..400 {
        let n = 3 + usize::try_from(lcg(&mut state) % 6).unwrap_or(0);
        let base = 1_000_000.0_f32;
        let mut data: Vec<f32> = (0..n)
            .map(|_| base + 0.0625 * f32::from(u16::try_from(lcg(&mut state) % 64).unwrap_or(0)))
            .collect();
        let sum: f64 = data.iter().map(|&x| f64::from(x)).sum();
        let want = <f32 as ricemath_descriptive_stats::Float>::from_f64(
            sum / f64::from(u32::try_from(n).unwrap_or(1)),
        );
        let trimmed = trimmed_mean(&mut data.clone(), 0.0_f32).unwrap_or(f32::NAN);
        let winsorized = winsorized_mean(&mut data, 0.0_f32).unwrap_or(f32::NAN);
        assert!((trimmed - want).abs() <= 0.0625, "{trimmed} {want}");
        assert!((winsorized - want).abs() <= 0.0625, "{winsorized} {want}");
    }
}

#[test]
fn constant_data_has_zero_variance_and_no_shape() {
    for data in [[0.1_f64; 3], [0.7; 3], [0.3; 3]] {
        assert_eq!(variance(&data, Bias::Biased), Ok(0.0));
        assert_eq!(variance(&data, Bias::Corrected), Ok(0.0));
    }
    assert_eq!(variance(&[0.1_f32; 7], Bias::Biased), Ok(0.0));
    assert_eq!(variance(&[0.7_f32; 5], Bias::Corrected), Ok(0.0));
    for bias in [Bias::Biased, Bias::Corrected] {
        assert!(matches!(
            ricemath_descriptive_stats::moments::skewness(&[0.1_f64; 5], bias),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            ricemath_descriptive_stats::moments::kurtosis(&[0.1_f64; 5], bias),
            Err(Error::NoValue { .. })
        ));
    }
}

#[test]
fn variance_uses_the_residual_term_with_the_right_sign_and_size() {
    // Deviations 0, 0, d from the rounded center give a nonzero residual; the exact variances
    // of the three values are d^2 / 4.5 (biased) and d^2 / 3 (corrected), d = 2^-4.
    let data = [offset(0.0), offset(0.0), offset(0.0625)];
    let biased = variance(&data, Bias::Biased).unwrap_or(f32::NAN);
    let corrected = variance(&data, Bias::Corrected).unwrap_or(f32::NAN);
    let near = |got: f32, want: f64| (f64::from(got) - want).abs() <= 1e-6 * want;
    assert!(near(biased, 1.0 / 1152.0), "{biased:e}");
    assert!(near(corrected, 1.0 / 768.0), "{corrected:e}");
}

#[test]
fn quantile_interpolates_without_overflow() {
    let v = [-f64::MAX, f64::MAX];
    assert_eq!(quantile_sorted(&v, 0.5, QuantileType::Type7), Ok(0.0));
    let q = quantile_sorted(&v, 0.25, QuantileType::Type7).unwrap_or(f64::NAN);
    assert!(close(q, -f64::MAX / 2.0));
    let q = quantile_sorted(&v, 0.75, QuantileType::Type7).unwrap_or(f64::NAN);
    assert!(close(q, f64::MAX / 2.0));
}

#[test]
fn quantile_index_over_many_lengths() {
    for n in 1..40_u32 {
        let v: Vec<f64> = (1..=n).map(f64::from).collect();
        assert_eq!(quantile_sorted(&v, 0.0, QuantileType::Type7), Ok(1.0));
        assert_eq!(
            quantile_sorted(&v, 1.0, QuantileType::Type7),
            Ok(f64::from(n))
        );
        assert_eq!(
            quantile_sorted(&v, 1.0, QuantileType::Type1),
            Ok(f64::from(n))
        );
    }
}

fn exact_error<T: ricemath_descriptive_stats::Float>(x: &[T], y: &[T], scratch_len: usize) -> bool {
    let mut scratch = vec![T::ZERO; scratch_len];
    matches!(
        mann_whitney(
            x,
            y,
            Alternative::TwoSided,
            Method::Exact,
            false,
            &mut scratch
        ),
        Err(Error::InvalidInput { .. })
    )
}

fn run_exact<T: ricemath_descriptive_stats::Float>(m: u32, n: u32, scratch_len: usize) -> bool {
    let x: Vec<T> = (1..=m).map(|i| T::from_f64(f64::from(i))).collect();
    let y: Vec<T> = (m + 1..=m + n).map(|i| T::from_f64(f64::from(i))).collect();
    !exact_error(&x, &y, scratch_len)
}

#[test]
fn exact_test_count_limit_depends_on_the_mantissa() {
    // C(56, 28) is above 2^51 and below 2^55: refused for f64.
    assert!(!run_exact::<f64>(28, 28, 400));
    // C(52, 26) is below 2^51: accepted for f64.
    assert!(run_exact::<f64>(26, 26, 400));
    // C(26, 13) is above 2^22 and below 2^26: refused for f32.
    assert!(!run_exact::<f32>(13, 13, 100));
    // C(24, 12) is below 2^22: accepted for f32.
    assert!(run_exact::<f32>(12, 12, 100));
}

#[test]
fn exact_probabilities_are_exact_counts() {
    let mut s = [0.0_f64; 8];
    let x = [1.0_f64, 2.0];
    let y = [3.0_f64, 4.0];
    let run = |alt, s: &mut [f64]| {
        mann_whitney(&x, &y, alt, Method::Exact, false, s).map(|r| (r.statistic, r.p_value))
    };
    assert_eq!(run(Alternative::Less, &mut s), Ok((0.0, 1.0 / 6.0)));
    assert_eq!(run(Alternative::Greater, &mut s), Ok((0.0, 1.0)));
    assert_eq!(run(Alternative::TwoSided, &mut s), Ok((0.0, 1.0 / 3.0)));
    let centre = mann_whitney(
        &[1.0_f64, 4.0],
        &[2.0, 3.0],
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut s,
    );
    assert_eq!(centre.map(|r| (r.statistic, r.p_value)), Ok((2.0, 1.0)));
}

#[test]
fn fisher_small_table_probabilities() {
    let t = [[3, 1], [1, 3]];
    let two = fisher_exact::<f64>(t, Alternative::TwoSided).map(|r| r.p_value);
    let less = fisher_exact::<f64>(t, Alternative::Less).map(|r| r.p_value);
    let greater = fisher_exact::<f64>(t, Alternative::Greater).map(|r| r.p_value);
    assert!(close(two.unwrap_or(f64::NAN), 34.0 / 70.0));
    assert!(close(less.unwrap_or(f64::NAN), 69.0 / 70.0));
    assert!(close(greater.unwrap_or(f64::NAN), 17.0 / 70.0));
}

#[test]
fn fisher_counts_above_2_pow_32_keep_their_high_word() {
    // The margins leave two possible values of the first cell, with probabilities
    // 2^32 / (2^32 + 1) and 1 / (2^32 + 1) (exact mathematics).
    let big = 1_u64 << 32;
    let t = [[big, 0], [0, 1]];
    let tail = 1.0 / (f64::from(u32::MAX) + 2.0);
    let two = fisher_exact::<f64>(t, Alternative::TwoSided).map(|r| r.p_value);
    let greater = fisher_exact::<f64>(t, Alternative::Greater).map(|r| r.p_value);
    let less = fisher_exact::<f64>(t, Alternative::Less).map(|r| r.p_value);
    assert!(close(two.unwrap_or(f64::NAN), tail));
    assert!(close(greater.unwrap_or(f64::NAN), tail));
    assert_eq!(less, Ok(1.0));
    assert_eq!(fisher_conditional_odds_ratio::<f64>(t), Ok(f64::INFINITY));
}
