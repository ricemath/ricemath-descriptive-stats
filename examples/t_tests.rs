//! The examples of the t test pages, printed.

mod t_test_one_sample {
    use ricemath_descriptive_stats::t_test_one_sample;
    pub(crate) fn run() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [4.8_f64, 5.1, 5.3, 4.9, 5.2, 5.0];
        let r = t_test_one_sample(&x, 5.0, 0.95)?;
        println!("t = {:.4}", r.statistic);
        println!("df = {:.4}", r.df);
        println!("p = {:.4}", r.p_two_sided);
        println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
        Ok(())
    }
}

mod t_test_paired {
    use ricemath_descriptive_stats::t_test_paired;
    pub(crate) fn run() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [12.1_f64, 11.4, 13.0, 12.7, 11.9];
        let y = [11.2_f64, 11.0, 12.1, 12.5, 11.1];
        let r = t_test_paired(&x, &y, 0.95)?;
        println!("t = {:.4}", r.statistic);
        println!("df = {:.4}", r.df);
        println!("p = {:.4}", r.p_two_sided);
        println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
        Ok(())
    }
}

mod t_test_two_sample {
    use ricemath_descriptive_stats::{Variances, t_test_two_sample};
    pub(crate) fn run() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [5.1_f64, 4.9, 5.6, 5.2, 5.0];
        let y = [6.0, 6.4, 5.8, 6.9, 6.1, 6.5];
        let r = t_test_two_sample(&x, &y, Variances::Welch, 0.95)?;
        println!("t = {:.4}", r.statistic);
        println!("df = {:.4}", r.df);
        println!("p = {:.4}", r.p_two_sided);
        println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
        Ok(())
    }
}

mod t_test_one_sample_from_summary {
    use ricemath_descriptive_stats::t_test_one_sample_from_summary;
    pub(crate) fn run() -> Result<(), ricemath_descriptive_stats::Error> {
        let r = t_test_one_sample_from_summary(5.2_f64, 0.8, 25, 5.0, 0.95)?;
        println!("t = {:.4}", r.statistic);
        println!("df = {:.4}", r.df);
        println!("p = {:.4}", r.p_two_sided);
        println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
        Ok(())
    }
}

mod t_test_two_sample_from_summary {
    use ricemath_descriptive_stats::{Variances, t_test_two_sample_from_summary};
    pub(crate) fn run() -> Result<(), ricemath_descriptive_stats::Error> {
        let r = t_test_two_sample_from_summary(
            20.14458_f64,
            6.4147,
            249,
            30.48101,
            6.10771,
            79,
            Variances::Pooled,
            0.95,
        )?;
        println!("t = {:.4}", r.statistic);
        println!("df = {:.4}", r.df);
        println!("p = {:.4}", r.p_two_sided);
        println!("interval = ({:.4}, {:.4})", r.ci_low, r.ci_high);
        Ok(())
    }
}

mod cohen_d {
    use ricemath_descriptive_stats::cohen_d;
    pub(crate) fn run() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [5.1_f64, 4.9, 5.6, 5.2, 5.0];
        let y = [6.0, 6.4, 5.8, 6.9, 6.1, 6.5];
        let d = cohen_d(&x, &y)?;
        println!("d = {:.4}", d);
        Ok(())
    }
}

mod hedges_g {
    use ricemath_descriptive_stats::hedges_g;
    pub(crate) fn run() -> Result<(), ricemath_descriptive_stats::Error> {
        let x = [5.1_f64, 4.9, 5.6, 5.2, 5.0];
        let y = [6.0, 6.4, 5.8, 6.9, 6.1, 6.5];
        let g = hedges_g(&x, &y)?;
        println!("g = {:.4}", g);
        Ok(())
    }
}

fn main() -> Result<(), ricemath_descriptive_stats::Error> {
    println!("==t_test_one_sample");
    t_test_one_sample::run()?;
    println!("==t_test_paired");
    t_test_paired::run()?;
    println!("==t_test_two_sample");
    t_test_two_sample::run()?;
    println!("==t_test_one_sample_from_summary");
    t_test_one_sample_from_summary::run()?;
    println!("==t_test_two_sample_from_summary");
    t_test_two_sample_from_summary::run()?;
    println!("==cohen_d");
    cohen_d::run()?;
    println!("==hedges_g");
    hedges_g::run()?;
    Ok(())
}
