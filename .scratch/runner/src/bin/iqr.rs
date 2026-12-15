use ricemath_descriptive_stats::{QuantileType, iqr};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    println!("{}", iqr(&mut data, QuantileType::Type7)?);
    Ok(())
}
