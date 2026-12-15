use ricemath_descriptive_stats::{Alternative, fisher_odds_ratio_interval};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [[3_u64, 1], [1, 3]];
    let (lower, upper) = fisher_odds_ratio_interval::<f64>(table, 0.95, Alternative::TwoSided)?;
    println!("lower = {lower}");
    println!("upper = {upper}");
    Ok(())
}
