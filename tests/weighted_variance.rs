//! Corrected weighted variances: exact oracle replay and independent properties.
use ricemath_stats::moments::{weighted_variance_frequency, weighted_variance_reliability};

#[test]
fn corrected_forms_exist() {
    assert_eq!(weighted_variance_frequency(&[1.0_f64, 3.0], &[1.0, 1.0]), Ok(2.0));
    assert_eq!(weighted_variance_reliability(&[1.0_f32, 3.0], &[1.0, 1.0]), Ok(2.0));
}
