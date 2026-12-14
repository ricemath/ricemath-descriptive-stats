use ricemath_descriptive_stats::{Alternative, pearson_test};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    let result = pearson_test(&x, &y, Alternative::TwoSided)?;
    println!("r = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
