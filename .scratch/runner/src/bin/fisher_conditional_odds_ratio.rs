use ricemath_descriptive_stats::fisher_conditional_odds_ratio;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [[3_u64, 1], [1, 3]];
    println!("{}", fisher_conditional_odds_ratio::<f64>(table)?);
    Ok(())
}
