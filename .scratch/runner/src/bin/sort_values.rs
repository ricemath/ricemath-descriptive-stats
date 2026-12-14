use ricemath_descriptive_stats::sort_values;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [3.0_f64, 1.0, 2.0];
    sort_values(&mut data)?;
    println!("{data:?}");
    Ok(())
}
