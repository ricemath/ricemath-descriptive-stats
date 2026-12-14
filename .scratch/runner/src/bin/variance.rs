use ricemath_descriptive_stats::{Bias, variance};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", variance(&data, Bias::Corrected)?);
    Ok(())
}
