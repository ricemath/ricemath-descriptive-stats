use ricemath_descriptive_stats::{Bias, kurtosis};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [1.0_f64, 2.0, 3.0, 4.0, 10.0];
    println!("{}", kurtosis(&data, Bias::Biased)?);
    Ok(())
}
