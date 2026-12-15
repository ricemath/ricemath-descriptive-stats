use ricemath_descriptive_stats::{Bias, QuantileType, mean, median, quantile, variance};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut data = [4.0_f64, 1.0, 3.0, 2.0];
    let average = mean(&data)?;
    let sample_variance = variance(&data, Bias::Corrected)?;
    let center = median(&mut data)?;
    let upper_quartile = quantile(&mut data, 0.75, QuantileType::Type7)?;
    println!("mean = {average}");
    println!("variance = {sample_variance}");
    println!("median = {center}");
    println!("upper quartile = {upper_quartile}");
    Ok(())
}
