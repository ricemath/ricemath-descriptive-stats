use ricemath_descriptive_stats::weighted_variance_reliability;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let weights = [1.0_f64, 2.0, 2.0, 3.0];
    println!("{}", weighted_variance_reliability(&data, &weights)?);
    Ok(())
}
