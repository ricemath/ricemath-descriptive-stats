//! The examples of the number types section: each form gives the output that the text shows.

use ricemath_descriptive_stats::{ExactNumber, moments};

#[test]
fn the_plain_form_takes_f64_and_f32() {
    assert_eq!(moments::mean(&[1.0_f64, 3.0]), Ok(2.0));
    assert_eq!(moments::mean(&[1.0_f32, 2.0]), Ok(1.5));
}

#[test]
fn the_ratio_form_takes_integers_and_exact_ratios() {
    assert_eq!(moments::mean_ratio(&[1_i64, 2], &mut [0.0; 2]), Ok(1.5));
    assert_eq!(
        moments::mean_ratio(&[(1_i64, 3_i64), (1, 6)], &mut [0.0; 2]),
        Ok(0.25)
    );
}

#[test]
fn an_integer_that_f64_cannot_hold_is_an_error_in_the_ratio_form() {
    let big = 9_007_199_254_740_993_i64;
    assert_eq!(big.to_f64(), None);
    assert!(moments::mean_ratio(&[big, 1], &mut [0.0; 2]).is_err());
}
