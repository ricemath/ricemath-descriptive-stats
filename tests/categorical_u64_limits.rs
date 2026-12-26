//! Counts above `u32::MAX` must not depend on the width of `usize`.

use ricemath_descriptive_stats::categorical::chi_square_independence;

#[test]
fn table_with_counts_above_u32_max_is_accepted() {
    // Total 2^33 + 2 is below 2^53, so every f64 result is exact and must be Ok.
    let table = [4_294_967_296_u64, 1, 1, 4_294_967_296];
    assert!(chi_square_independence::<f64>(&table, 2, 2, false).is_ok());
}

#[test]
fn table_at_two_pow_53_is_refused_in_f64() {
    // The total 2^53 is not below 2^53, so it is refused exactly as before.
    let table = [1_u64 << 52, 1 << 52, 1, 0];
    assert!(chi_square_independence::<f64>(&table, 2, 2, false).is_err());
}
