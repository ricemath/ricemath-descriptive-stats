//! Counts above `u32::MAX` must give the same answer on every pointer width. These tests do not
//! depend on `usize`: they use `u64` counts at the limits 2^32, 2^53 + 1 (f64) and 2^24 + 1 (f32)
//! and a count of 5 000 000 000 (the WebAssembly case). Closed forms check the results.

use ricemath_descriptive_stats::Error;
use ricemath_descriptive_stats::categorical::{mcnemar, phi_coefficient};

#[test]
fn f64_table_at_two_to_the_32_is_computed() {
    // statistic = (b - c)^2 / (b + c) = 2^64 / 2^32 = 2^32, exact in f64
    let r = mcnemar::<f64>(1_u64 << 32, 0, false).expect("2^32 is exact in f64");
    assert_eq!(r.statistic, 4_294_967_296.0);
}

#[test]
fn f64_table_at_two_to_the_53_is_refused_and_two_to_the_53_minus_one_is_accepted() {
    assert!(mcnemar::<f64>((1_u64 << 53) - 1, 0, false).is_ok());
    assert!(matches!(
        mcnemar::<f64>((1_u64 << 53) + 1, 0, false),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        mcnemar::<f64>(1_u64 << 53, 0, false),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn f32_table_at_two_to_the_24_is_refused_and_two_to_the_24_minus_one_is_accepted() {
    assert!(mcnemar::<f32>((1_u64 << 24) - 1, 0, false).is_ok());
    assert!(matches!(
        mcnemar::<f32>(1_u64 << 24, 0, false),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        mcnemar::<f32>((1_u64 << 24) + 1, 0, false),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn wasm_case_count_of_five_billion_matches_closed_form() {
    // b = 5e9, c = 0: statistic = b^2 / b = b, exact in f64 (b^2 = 25e18 = 5^20 * 2^18 < 2^53 * 2^18)
    let r = mcnemar::<f64>(5_000_000_000, 0, false).expect("5e9 is exact in f64");
    assert_eq!(r.statistic, 5_000_000_000.0);
}

#[test]
fn phi_with_a_large_cell_is_computed_on_every_width() {
    // phi of [[a, 0], [0, d]] is 1 for any positive a and d
    let phi = phi_coefficient::<f64>(5_000_000_000, 0, 0, 5_000_000_000).expect("exact in f64");
    assert!((phi - 1.0).abs() < 1e-12);
}
