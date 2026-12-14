use ricemath_descriptive_stats::mad;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut scratch = [0.0_f64; 5];
    println!("{}", mad(&mut data, &mut scratch)?);
    Ok(())
}
