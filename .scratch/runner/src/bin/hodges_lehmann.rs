use ricemath_descriptive_stats::hodges_lehmann;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [4.0_f64, 1.0, 3.0, 2.0];
    let mut scratch = [0.0_f64; 10];
    println!("{}", hodges_lehmann(&data, &mut scratch)?);
    Ok(())
}
