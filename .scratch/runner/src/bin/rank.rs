use ricemath_descriptive_stats::{TieMethod, rank};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let data = [10.0_f64, 20.0, 10.0, 30.0];
    let mut order = [0_usize; 4];
    let mut out = [0.0_f64; 4];
    rank(&data, TieMethod::Average, &mut order, &mut out)?;
    println!("{out:?}");
    Ok(())
}
