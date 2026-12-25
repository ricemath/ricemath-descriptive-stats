//! Examples of the functions of `categorical`: the same programs as the user pages.

use ricemath_descriptive_stats::{
    Error, chi_square_gof, chi_square_gof_uniform, chi_square_independence, cramers_v,
    expected_counts, g_test_gof, g_test_independence, mcnemar, phi_coefficient,
};

fn chi_square_independence_example() -> Result<(), Error> {
    let table = [10_u64, 20, 30, 40];
    let r = chi_square_independence::<f64>(&table, 2, 2, false)?;
    println!("chi-square = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    println!("smallest expected count = {}", r.min_expected);
    Ok(())
}

fn expected_counts_example() -> Result<(), Error> {
    let table = [10_u64, 20, 30, 40];
    let mut out = [0.0_f64; 4];
    expected_counts(&table, 2, 2, &mut out)?;
    println!("expected = {out:?}");
    Ok(())
}

fn chi_square_gof_example() -> Result<(), Error> {
    let observed = [6_u64, 4];
    let r = chi_square_gof::<f64>(&observed, &[5.0, 5.0], 0)?;
    println!("chi-square = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}

fn chi_square_gof_uniform_example() -> Result<(), Error> {
    let observed = [12_u64, 8, 9, 11];
    let r = chi_square_gof_uniform::<f64>(&observed)?;
    println!("chi-square = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}

fn g_test_gof_example() -> Result<(), Error> {
    let observed = [6_u64, 4];
    let r = g_test_gof::<f64>(&observed, &[5.0, 5.0], 0)?;
    println!("G = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}

fn g_test_independence_example() -> Result<(), Error> {
    let table = [10_u64, 20, 30, 40];
    let r = g_test_independence::<f64>(&table, 2, 2)?;
    println!("G = {}", r.statistic);
    println!("df = {}", r.df);
    println!("p-value = {}", r.p_value);
    Ok(())
}

fn cramers_v_example() -> Result<(), Error> {
    let table = [10_u64, 20, 30, 40];
    let v = cramers_v::<f64>(&table, 2, 2)?;
    println!("V = {v}");
    Ok(())
}

fn phi_coefficient_example() -> Result<(), Error> {
    let phi = phi_coefficient::<f64>(10, 20, 30, 40)?;
    println!("phi = {phi}");
    Ok(())
}

fn mcnemar_example() -> Result<(), Error> {
    let r = mcnemar::<f64>(2, 10, true)?;
    println!("statistic = {}", r.statistic);
    println!("p-value = {}", r.p_value);
    Ok(())
}

fn main() -> Result<(), Error> {
    println!("== chi_square_independence");
    chi_square_independence_example()?;
    println!("== expected_counts");
    expected_counts_example()?;
    println!("== chi_square_gof");
    chi_square_gof_example()?;
    println!("== chi_square_gof_uniform");
    chi_square_gof_uniform_example()?;
    println!("== g_test_gof");
    g_test_gof_example()?;
    println!("== g_test_independence");
    g_test_independence_example()?;
    println!("== cramers_v");
    cramers_v_example()?;
    println!("== phi_coefficient");
    phi_coefficient_example()?;
    println!("== mcnemar");
    mcnemar_example()?;
    Ok(())
}
