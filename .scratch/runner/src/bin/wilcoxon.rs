use ricemath_descriptive_stats::{Alternative, Method, ZeroMethod, wilcoxon};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let differences = [1.5_f64, -0.5, 2.5, 3.0, -1.0, 4.0];
    let mut scratch = [0.0_f64; 16];
    let result = wilcoxon(
        &differences,
        ZeroMethod::Wilcox,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )?;
    println!("T+ = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
