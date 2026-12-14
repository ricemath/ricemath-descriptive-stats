use ricemath_descriptive_stats::trimmed_mean;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    println!("{}", trimmed_mean(&mut data, 0.2)?);
    Ok(())
}
