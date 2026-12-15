use ricemath_descriptive_stats::weighted_median;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0];
    let mut weights = [1.0_f64, 1.0, 1.0, 5.0];
    println!("{}", weighted_median(&mut data, &mut weights)?);
    Ok(())
}
