//! Tests that pin results which a wrong sign, operator or comparison would change in the
//! correlation, fisher, moments, `mann_whitney` and scale modules.

use ricemath_descriptive_stats::correlation::{kendall_tau_b, kendall_tau_b_merge};
use ricemath_descriptive_stats::fisher::fisher_exact;
use ricemath_descriptive_stats::mann_whitney::mann_whitney;
use ricemath_descriptive_stats::moments::kurtosis;
use ricemath_descriptive_stats::scale::qn;
use ricemath_descriptive_stats::{Alternative, Bias, Error, Method};

// Four values without ties: 6 pairs, 5 concordant, 1 discordant, so tau = 4 / 6.
// The pair count of an even length is (n / 2) (n - 1); a wrong count changes the quotient.
#[test]
fn kendall_even_length_uses_the_exact_pair_count() {
    let x = [1.0_f64, 2.0, 3.0, 4.0];
    let y = [1.0_f64, 2.0, 4.0, 3.0];
    let expected = 4.0_f64 / 6.0;
    assert_eq!(kendall_tau_b(&x, &y), Ok(expected));
    let mut scratch = [0.0_f64; 12];
    assert_eq!(kendall_tau_b_merge(&x, &y, &mut scratch), Ok(expected));
}

// Ties in `y` are not inversions: the merge count has to agree with the quadratic count.
#[test]
fn kendall_merge_agrees_with_quadratic_on_ties() {
    let cases: [(&[f64], &[f64]); 3] = [
        (&[1.0, 2.0, 3.0, 4.0, 5.0], &[1.0, 1.0, 2.0, 2.0, 3.0]),
        (&[1.0, 2.0, 3.0, 4.0], &[2.0, 2.0, 1.0, 1.0]),
        (&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[3.0, 1.0, 3.0, 1.0, 3.0, 2.0]),
    ];
    for (x, y) in cases {
        let mut scratch = [0.0_f64; 18];
        let quadratic = kendall_tau_b(x, y).unwrap();
        let merge = kendall_tau_b_merge(x, y, &mut scratch).unwrap();
        assert!((quadratic - merge).abs() <= 1e-15, "{quadratic} {merge}");
    }
}

// Four values give 6 distances, so a scratch slice of exactly 6 is enough and the
// selected distance only comes from those 6.
#[test]
fn qn_even_length_needs_exactly_the_pair_count() {
    let data = [1.0_f64, 2.0, 4.0, 8.0];
    let mut exact = [0.0_f64; 6];
    let from_exact = qn(&data, &mut exact);
    assert!(from_exact.is_ok());
    let mut wide = [0.0_f64; 8];
    assert_eq!(qn(&data, &mut wide), from_exact);
    let mut short = [0.0_f64; 5];
    assert!(matches!(
        qn(&data, &mut short),
        Err(Error::InvalidInput { name: "scratch", .. })
    ));
}

// The one-sided p-value of the extreme table is below the smallest normal value; weights
// under that value are dropped, so the result is exactly zero and the walk stops.
#[test]
fn fisher_extreme_table_underflows_to_zero() {
    let result = fisher_exact::<f64>([[0, 525], [525, 0]], Alternative::Less).unwrap();
    assert_eq!(result.p_value, 0.0);
    assert_eq!(result.statistic, 0.0);
    let two = fisher_exact::<f64>([[0, 525], [525, 0]], Alternative::TwoSided).unwrap();
    assert_eq!(two.p_value, 0.0);
}

// Constant data (also one value) have zero variance: the reason names it.
#[test]
fn constant_data_report_zero_variance() {
    for data in [&[3.0_f64, 3.0, 3.0][..], &[5.0_f64][..]] {
        match kurtosis(data, Bias::Biased) {
            Err(Error::NoValue { reason }) => assert!(reason.contains("variance"), "{reason}"),
            Err(Error::InvalidInput { .. }) if data.len() == 1 => {}
            other => panic!("unexpected {other:?}"),
        }
    }
}

// The exact null count C(n + 1, 1) = 2^22 equals the f32 limit and is accepted.
#[test]
fn mann_whitney_exact_count_at_the_f32_limit() {
    let n: usize = (1 << 22) - 1;
    let x = [0.5_f32];
    let y: Vec<f32> = (0..n).map(|i| i as f32).collect();
    let mut scratch = vec![0.0_f32; n + 1];
    let result = mann_whitney(&x, &y, Alternative::TwoSided, Method::Exact, false, &mut scratch);
    assert!(result.is_ok(), "{result:?}");
}
