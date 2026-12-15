use ricemath_descriptive_stats::{Alternative, fisher_exact};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let table = [[3_u64, 1], [1, 3]];
    let result = fisher_exact::<f64>(table, Alternative::TwoSided)?;
    println!("odds ratio = {}", result.statistic);
    println!("p-value = {}", result.p_value);
    Ok(())
}
