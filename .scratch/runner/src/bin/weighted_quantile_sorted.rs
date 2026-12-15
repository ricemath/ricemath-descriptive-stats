use ricemath_descriptive_stats::weighted_quantile_sorted;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let sorted = [1.0_f64, 2.0, 3.0, 4.0];
    let weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_quantile_sorted(&sorted, &weights, 0.5)?);
    Ok(())
}
