use ricemath_descriptive_stats::{QuantileType, quantile};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", quantile(&mut data, 0.75, QuantileType::Type7)?);
    Ok(())
}
