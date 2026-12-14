use ricemath_descriptive_stats::weighted_variance;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_variance(&data, &weights)?);
    Ok(())
}
