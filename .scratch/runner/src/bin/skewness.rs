use ricemath_descriptive_stats::{Bias, skewness};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [1.0_f64, 2.0, 3.0, 10.0];
    println!("{}", skewness(&data, Bias::Biased)?);
    Ok(())
}
