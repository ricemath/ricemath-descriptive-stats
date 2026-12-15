use ricemath_descriptive_stats::mean;

fn main() {
    let data = [1.0_f64, f64::NAN, 3.0];
    match mean(&data) {
        Ok(value) => println!("mean = {value}"),
        Err(error) => println!("error: {error}"),
    }
}
