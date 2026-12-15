use ricemath_descriptive_stats::{Alternative, spearman_test};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    let mut scratch = [0.0_f64; 15];
    let result = spearman_test(&x, &y, Alternative::TwoSided, &mut scratch)?;
    println!("rho = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
