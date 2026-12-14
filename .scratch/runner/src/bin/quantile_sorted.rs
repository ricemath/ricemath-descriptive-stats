use ricemath_descriptive_stats::{QuantileType, quantile_sorted};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let sorted = [1.0_f64, 2.0, 3.0, 4.0];
    println!("{}", quantile_sorted(&sorted, 0.25, QuantileType::Type7)?);
    Ok(())
}
