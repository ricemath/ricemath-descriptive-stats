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
        (s.variance, 4.571_428_571, "variance"),
        (s.std_dev, 2.138_089_935, "sd"),
        (s.std_error, 0.755_928_946, "se"),
        (s.mean_low, 3.212_512_082, "low"),
        (s.mean_high, 6.787_487_918, "high"),
        (s.q1, 4.0, "q1"),
        (s.median, 4.5, "median"),
        (s.q3, 5.5, "q3"),
        (s.skewness.unwrap(), 0.818_487_553, "skew"),
        (s.kurtosis.unwrap(), 0.940_625, "kurt"),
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
    near(s.std_dev, 0.512_835_256, 1e-8, "sd");
    near(s.mean_low, 11.671_067_551, 1e-9, "low");
    near(s.mean_high, 12.648_932_449, 1e-9, "high");
    near(s.skewness.unwrap(), 0.607_225_889, 1e-8, "skew");
    near(s.kurtosis.unwrap(), -0.439_936_966, 1e-8, "kurt");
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
        (c.difference, 1.046_666_667, "diff"),
        (c.t, 4.482_970_450, "t"),
        (c.df, 5.995_910_029, "df"),
        (c.p_two_sided, 0.004_186_115, "p"),
        (c.difference_low, 0.475_276_640, "lo"),
        (c.difference_high, 1.618_056_694, "hi"),
        (c.cohen_d, 2.864_823_591, "d"),
        (c.hedges_g, 2.619_267_283, "g"),
        (c.g_low, 1.004_810_848, "glo"),
        (c.g_high, 4.233_723_718, "ghi"),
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
        (c.t, -1.154_700_538, "t"),
        (c.df, 4.959_183_674, "df"),
        (c.p_two_sided, 0.300_802_707, "p"),
        (c.difference_low, -5.496_521_636, "lo"),
        (c.difference_high, 1.496_521_636, "hi"),
        (c.hedges_g, -0.711_708_846, "g"),
        (c.g_low, -2.006_360_180, "glo"),
        (c.g_high, 0.582_942_488, "ghi"),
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
        (c.sd_difference, 2.509_980_080, "sd"),
        (c.t, -4.098_005_709, "t"),
        (c.df, 4.0, "df"),
        (c.p_two_sided, 0.014_877_292, "p"),
        (c.difference_low, -7.716_551_901, "lo"),
        (c.difference_high, -1.483_448_099, "hi"),
        (c.effect_dz, -1.832_683_868, "dz"),
        (c.dz_low, -3.267_443_124, "dzlo"),
        (c.dz_high, -0.397_924_611, "dzhi"),
    ] {
        near(g, v, 1e-8, n);
    }
    let r = t_test_paired(&a, &b, 0.95).unwrap();
    assert_eq!(c.t.to_bits(), r.statistic.to_bits());
    assert_eq!(c.difference_low.to_bits(), r.ci_low.to_bits());
    let c = compare_paired(&[1.0, 2.0, 3.0, 4.0], &[2.0, 2.0, 5.0, 7.0], 0.90).unwrap();
    near(c.mean_difference, 1.5, 1e-9, "mean");
    near(c.t, 2.323_790_008, 1e-8, "t");
    near(c.p_two_sided, 0.102_728_079, 1e-8, "p");
    near(c.effect_dz, 1.161_895_004, 1e-8, "dz");
    near(c.dz_low, 0.097_495_492, 1e-8, "dzlo");
    near(c.dz_high, 2.226_294_516, 1e-8, "dzhi");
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
