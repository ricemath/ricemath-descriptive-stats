//! Tests for the error values of the correlation functions when only one input is constant.

use ricemath_descriptive_stats::Error;
use ricemath_descriptive_stats::correlation::{kendall_tau_b, kendall_tau_b_merge, pearson};

const ONE: [f64; 3] = [1.0, 1.0, 1.0];
const RISING: [f64; 3] = [1.0, 2.0, 3.0];

#[test]
fn pearson_one_constant_input_is_zero_variance() {
    let want = Err(Error::NoValue {
        reason: "zero variance",
    });
    assert_eq!(pearson(&ONE, &RISING), want);
    assert_eq!(pearson(&RISING, &ONE), want);
}

#[test]
fn kendall_one_constant_input_is_all_pairs_tied() {
    let want = Err(Error::NoValue {
        reason: "all pairs tied in an input",
    });
    assert_eq!(kendall_tau_b(&ONE, &RISING), want);
    assert_eq!(kendall_tau_b(&RISING, &ONE), want);
}

#[test]
fn kendall_merge_one_constant_input_is_all_pairs_tied() {
    let want = Err(Error::NoValue {
        reason: "all pairs tied in an input",
    });
    assert_eq!(kendall_tau_b_merge(&ONE, &RISING, &mut [0.0; 9]), want);
    assert_eq!(kendall_tau_b_merge(&RISING, &ONE, &mut [0.0; 9]), want);
}
