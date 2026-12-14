use ricemath_descriptive_stats::mean;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", mean(&data)?);
    Ok(())
}
