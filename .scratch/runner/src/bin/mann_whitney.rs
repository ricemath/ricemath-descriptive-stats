use ricemath_descriptive_stats::{Alternative, Method, mann_whitney};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.1_f64, 2.3, 3.2];
    let y = [4.5_f64, 5.1, 6.7, 7.2];
    let mut scratch = [0.0_f64; 12];
    let result = mann_whitney(
        &x,
        &y,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    println!("U = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
