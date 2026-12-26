//! Given the worked examples of the task, when the whole-task functions run, then each field agrees; each field equals the direct call; bad input names its argument.
use ricemath_descriptive_stats::whole_task::{compare_paired, compare_two_groups, describe_sample};
use ricemath_descriptive_stats::{
    Bias, Error, QuantileType, Variances, cohen_d, hedges_g, kurtosis, skewness, t_test_one_sample,
    t_test_paired, t_test_two_sample,
};

fn near(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1.0),
        "{what}: got {got}, want {want}"
    );
}

fn bad(e: Result<impl core::fmt::Debug, Error>, name: &str) {
    match e {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("want InvalidInput {name}, got {other:?}"),
    }
}

#[test]
fn describe_worked_example_one() {
    let d = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
    let mut w = [0.0; 8];
    let s = describe_sample(&d, 0.95, &mut w).unwrap();
    assert_eq!(s.count, 8);
    for (g, v, n) in [
        (s.mean, 5.0, "mean"),
        (s.variance, 4.571428571, "variance"),
        (s.std_dev, 2.138089935, "sd"),
        (s.std_error, 0.755928946, "se"),
        (s.mean_low, 3.212512082, "low"),
        (s.mean_high, 6.787487918, "high"),
        (s.q1, 4.0, "q1"),
        (s.median, 4.5, "median"),
        (s.q3, 5.5, "q3"),
        (s.skewness.unwrap(), 0.818487553, "skew"),
        (s.kurtosis.unwrap(), 0.940625, "kurt"),
    ] {
        near(g, v, 1e-8, n);
    }
    assert_eq!((s.smallest, s.largest, s.iqr), (2.0, 9.0, 1.5));
}

#[test]
fn describe_worked_example_two_and_direct_calls() {
    let d = [12.1, 11.6, 12.4, 12.9, 11.8];
    let mut w = [0.0; 6];
    let s = describe_sample(&d, 0.90, &mut w).unwrap();
    near(s.mean, 12.16, 1e-9, "mean");
    near(s.std_dev, 0.512835256, 1e-8, "sd");
    near(s.mean_low, 11.671067551, 1e-9, "low");
    near(s.mean_high, 12.648932449, 1e-9, "high");
    near(s.skewness.unwrap(), 0.607225889, 1e-8, "skew");
    near(s.kurtosis.unwrap(), -0.439936966, 1e-8, "kurt");
    let r = t_test_one_sample(&d, 0.0, 0.90).unwrap();
    assert_eq!(s.mean.to_bits(), r.estimate.to_bits());
    assert_eq!(s.std_error.to_bits(), r.standard_error.to_bits());
    assert_eq!(s.mean_low.to_bits(), r.ci_low.to_bits());
    assert_eq!(s.mean_high.to_bits(), r.ci_high.to_bits());
    assert_eq!(
        s.skewness.unwrap().to_bits(),
        skewness(&d, Bias::Corrected).unwrap().to_bits()
    );
    assert_eq!(
        s.kurtosis.unwrap().to_bits(),
        kurtosis(&d, Bias::Corrected).unwrap().to_bits()
    );
    let mut c = d;
    let q = ricemath_descriptive_stats::quantile::quantile(&mut c, 0.5, QuantileType::Type7);
    assert_eq!(s.median.to_bits(), q.unwrap().to_bits());
    // data is not changed
    assert_eq!(d, [12.1, 11.6, 12.4, 12.9, 11.8]);
}

#[test]
fn describe_small_and_constant() {
    let mut w = [0.0; 4];
    let s = describe_sample(&[1.0, 2.0], 0.95, &mut w).unwrap();
    assert!(s.skewness.is_none() && s.kurtosis.is_none());
    let s = describe_sample(&[1.0, 2.0, 4.0], 0.95, &mut w).unwrap();
    assert!(s.skewness.is_some() && s.kurtosis.is_none());
    let s = describe_sample(&[3.0, 3.0, 3.0, 3.0], 0.95, &mut w).unwrap();
    assert!(s.skewness.is_none() && s.kurtosis.is_none());
    assert_eq!((s.mean, s.std_error, s.mean_low), (3.0, 0.0, 3.0));
}

#[test]
fn two_groups_examples() {
    let x = [5.1, 4.9, 5.6, 5.8, 6.0];
    let y = [4.2, 4.4, 4.8, 4.1, 4.6, 4.5];
    let c = compare_two_groups(&x, &y, 0.95).unwrap();
    for (g, v, n) in [
        (c.difference, 1.046666667, "diff"),
        (c.t, 4.482970450, "t"),
        (c.df, 5.995910029, "df"),
        (c.p_two_sided, 0.004186115, "p"),
        (c.difference_low, 0.475276640, "lo"),
        (c.difference_high, 1.618056694, "hi"),
        (c.cohen_d, 2.864823591, "d"),
        (c.hedges_g, 2.619267283, "g"),
        (c.g_low, 1.004810848, "glo"),
        (c.g_high, 4.233723718, "ghi"),
    ] {
        near(g, v, 1e-8, n);
    }
    assert_eq!((c.count_x, c.count_y), (5, 6));
    let r = t_test_two_sample(&x, &y, Variances::Welch, 0.95).unwrap();
    assert_eq!(c.t.to_bits(), r.statistic.to_bits());
    assert_eq!(c.p_two_sided.to_bits(), r.p_two_sided.to_bits());
    assert_eq!(c.cohen_d.to_bits(), cohen_d(&x, &y).unwrap().to_bits());
    assert_eq!(c.hedges_g.to_bits(), hedges_g(&x, &y).unwrap().to_bits());

    let c = compare_two_groups(&[10.0, 12.0, 14.0], &[11.0, 13.0, 15.0, 17.0], 0.90).unwrap();
    for (g, v, n) in [
        (c.difference, -2.0, "diff"),
        (c.t, -1.154700538, "t"),
        (c.df, 4.959183674, "df"),
        (c.p_two_sided, 0.300802707, "p"),
        (c.difference_low, -5.496521636, "lo"),
        (c.difference_high, 1.496521636, "hi"),
        (c.hedges_g, -0.711708846, "g"),
        (c.g_low, -2.006360180, "glo"),
        (c.g_high, 0.582942488, "ghi"),
    ] {
        near(g, v, 1e-8, n);
    }
}

#[test]
fn paired_examples() {
    let b = [120.0, 132.0, 128.0, 141.0, 135.0];
    let a = [115.0, 128.0, 127.0, 133.0, 130.0];
    let c = compare_paired(&b, &a, 0.95).unwrap();
    for (g, v, n) in [
        (c.mean_difference, -4.6, "mean"),
        (c.sd_difference, 2.509980080, "sd"),
        (c.t, -4.098005709, "t"),
        (c.df, 4.0, "df"),
        (c.p_two_sided, 0.014877292, "p"),
        (c.difference_low, -7.716551901, "lo"),
        (c.difference_high, -1.483448099, "hi"),
        (c.effect_dz, -1.832683868, "dz"),
        (c.dz_low, -3.267443124, "dzlo"),
        (c.dz_high, -0.397924611, "dzhi"),
    ] {
        near(g, v, 1e-8, n);
    }
    let r = t_test_paired(&a, &b, 0.95).unwrap();
    assert_eq!(c.t.to_bits(), r.statistic.to_bits());
    assert_eq!(c.difference_low.to_bits(), r.ci_low.to_bits());
    let c = compare_paired(&[1.0, 2.0, 3.0, 4.0], &[2.0, 2.0, 5.0, 7.0], 0.90).unwrap();
    near(c.mean_difference, 1.5, 1e-9, "mean");
    near(c.t, 2.323790008, 1e-8, "t");
    near(c.p_two_sided, 0.102728079, 1e-8, "p");
    near(c.effect_dz, 1.161895004, 1e-8, "dz");
    near(c.dz_low, 0.097495492, 1e-8, "dzlo");
    near(c.dz_high, 2.226294516, 1e-8, "dzhi");
}

#[test]
fn bad_inputs_name_the_argument() {
    let ok = [1.0, 2.0, 4.0, 8.0];
    let mut w = [0.0; 4];
    let mut short = [0.0; 3];
    for c in [0.0, 1.0, -0.5, 1.5, f64::NAN, f64::INFINITY] {
        bad(describe_sample(&ok, c, &mut w), "confidence");
        bad(compare_two_groups(&ok, &ok, c), "confidence");
        bad(compare_paired(&ok, &ok, c), "confidence");
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let b = [1.0, v, 3.0];
        bad(describe_sample(&b, 0.95, &mut w), "data");
        bad(compare_two_groups(&b, &ok, 0.95), "x");
        bad(compare_two_groups(&ok, &b, 0.95), "y");
        bad(compare_paired(&b, &ok[..3], 0.95), "before");
        bad(compare_paired(&ok[..3], &b, 0.95), "after");
    }
    bad(describe_sample(&[1.0], 0.95, &mut w), "data");
    bad(describe_sample(&ok, 0.95, &mut short), "work");
    bad(compare_two_groups(&[1.0], &ok, 0.95), "x");
    bad(compare_two_groups(&ok, &[1.0], 0.95), "y");
    bad(compare_paired(&ok, &ok[..3], 0.95), "after");
    bad(compare_paired(&[1.0], &[2.0], 0.95), "before");
}

#[test]
fn no_value_for_zero_spread() {
    let c = [2.0, 2.0, 2.0];
    assert!(matches!(
        compare_two_groups(&c, &c, 0.95),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        compare_paired(&[1.0, 2.0, 3.0], &[2.0, 3.0, 4.0], 0.95),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn f32_runs() {
    let mut w = [0.0_f32; 5];
    let s = describe_sample(&[1.0_f32, 2.0, 3.0, 4.0, 9.0], 0.95, &mut w).unwrap();
    assert!((s.mean - 3.8).abs() < 1e-5);
}
