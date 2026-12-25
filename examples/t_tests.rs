//! The examples of the t test pages, printed.
use ricemath_descriptive_stats::{
    Variances, cohen_d, hedges_g, t_test_one_sample, t_test_one_sample_from_summary,
    t_test_paired, t_test_two_sample, t_test_two_sample_from_summary,
};

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    let r = t_test_one_sample(&[4.8_f64, 5.1, 5.3, 4.9, 5.2, 5.0], 5.0, 0.95)?;
    println!("one {} {} {} {} {}", r.statistic, r.df, r.p_two_sided, r.ci_low, r.ci_high);
    let r = t_test_paired(&[12.1_f64, 11.4, 13.0, 12.7, 11.9], &[11.2, 11.0, 12.1, 12.5, 11.1], 0.95)?;
    println!("paired {} {} {} {} {}", r.statistic, r.df, r.p_two_sided, r.ci_low, r.ci_high);
    let r = t_test_two_sample(&[5.1_f64, 4.9, 5.6, 5.2, 5.0], &[6.0, 6.4, 5.8, 6.9, 6.1, 6.5], Variances::Welch, 0.95)?;
    println!("two {} {} {} {} {}", r.statistic, r.df, r.p_two_sided, r.ci_low, r.ci_high);
    let r = t_test_one_sample_from_summary(5.2_f64, 0.8, 25, 5.0, 0.95)?;
    println!("onesum {} {} {} {} {}", r.statistic, r.df, r.p_two_sided, r.ci_low, r.ci_high);
    let r = t_test_two_sample_from_summary(20.14458_f64, 6.4147, 249, 30.48101, 6.10771, 79, Variances::Pooled, 0.95)?;
    println!("twosum {} {} {} {} {}", r.statistic, r.df, r.p_two_sided, r.ci_low, r.ci_high);
    println!("d {}", cohen_d(&[5.1_f64, 4.9, 5.6, 5.2, 5.0], &[6.0, 6.4, 5.8, 6.9, 6.1, 6.5])?);
    println!("g {}", hedges_g(&[5.1_f64, 4.9, 5.6, 5.2, 5.0], &[6.0, 6.4, 5.8, 6.9, 6.1, 6.5])?);
    Ok(())
}
