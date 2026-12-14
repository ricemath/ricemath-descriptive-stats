use ricemath_descriptive_stats::kendall_tau_b;

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let x = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let y = [2.0_f64, 1.0, 4.0, 3.0, 7.0];
    println!("{}", kendall_tau_b(&x, &y)?);
    Ok(())
}
