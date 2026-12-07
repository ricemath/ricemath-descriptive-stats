//! Tests that pin mutants found by the root-function mutation run (docs/mutants/3-root-functions.md).

use ricemath_descriptive_stats::kendall_tau_b;

/// Ties in `y` only: the tie correction of `y` is `pairs - n2`, and the one of `x` is `pairs`.
#[test]
fn kendall_tau_b_subtracts_the_ties_of_y() {
    let x = [1.0_f64, 2.0, 3.0];
    let y = [1.0_f64, 1.0, 2.0];
    // Three pairs; one pair tied in y; the two other pairs are concordant.
    let (pairs, n2, nc) = (3.0_f64, 1.0_f64, 2.0_f64);
    let want = nc / (pairs.sqrt() * (pairs - n2).sqrt());
    let got = kendall_tau_b(&x, &y).unwrap_or(f64::NAN);
    assert!(
        (got - want).abs() <= 4.0 * f64::EPSILON,
        "got {got}, want {want}"
    );
    let back = kendall_tau_b(&y, &x).unwrap_or(f64::NAN);
    assert!(
        (back - want).abs() <= 4.0 * f64::EPSILON,
        "got {back}, want {want}"
    );
}
