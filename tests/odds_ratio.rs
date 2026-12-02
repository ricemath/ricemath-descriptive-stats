//! Conditional odds ratio replay and interval properties.
use ricemath_stats::fisher::{fisher_conditional_odds_ratio, fisher_odds_ratio_interval};
use ricemath_stats::{Alternative, Error, Float};

#[test]
fn conditional_properties() -> Result<(), Error> {
    let table = [[8, 2], [1, 5]];
    let estimate = fisher_conditional_odds_ratio::<f64>(table)?;
    let (lower, upper) = fisher_odds_ratio_interval(table, 0.95, Alternative::TwoSided)?;
    assert!(lower <= estimate && estimate <= upper);
    let swapped = [[1, 5], [8, 2]];
    let inverse = fisher_conditional_odds_ratio::<f64>(swapped)?;
    assert!((estimate * inverse - 1.0).abs() < 1e-12);
    let (l, u) = fisher_odds_ratio_interval(swapped, 0.95, Alternative::TwoSided)?;
    assert!((lower * u - 1.0).abs() < 1e-12);
    assert!((upper * l - 1.0).abs() < 1e-12);
    let (l, u) = fisher_odds_ratio_interval(table, 0.99, Alternative::TwoSided)?;
    assert!(l <= lower && u >= upper);
    Ok(())
}
