use ricemath_descriptive_stats::sn;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [1.0_f64, 2.0, 3.0, 4.0, 100.0];
    let mut scratch = [0.0_f64; 10];
    println!("{}", sn(&data, &mut scratch)?);
    Ok(())
}
