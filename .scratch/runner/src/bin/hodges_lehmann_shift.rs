use ricemath_descriptive_stats::hodges_lehmann_shift;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [5.0_f64, 6.0, 7.0];
    let y = [1.0_f64, 2.0, 4.0];
    let mut scratch = [0.0_f64; 9];
    println!("{}", hodges_lehmann_shift(&x, &y, &mut scratch)?);
    Ok(())
}
