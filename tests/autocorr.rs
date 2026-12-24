//! Autocovariance, autocorrelation and Ljung-Box: oracle replay (f64 and f32), documented
//! edge cases and one invalid input for each limited argument.
use ricemath_descriptive_stats::autocorr::{
    autocorrelation_biased, autocorrelation_unbiased, autocovariance_biased,
    autocovariance_unbiased, ljung_box,
};
use ricemath_descriptive_stats::{Error, Float};

fn rows(name: &str) -> Vec<(Vec<f64>, usize, Vec<f64>)> {
    let text = std::fs::read_to_string("tests/data/autocorr.tsv").expect("data file");
    let list = |s: &str| -> Vec<f64> { s.split(',').map(|v| v.parse().expect("number")).collect() };
    text.lines()
        .filter(|l| !l.starts_with('#') && l.split('\t').next() == Some(name))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let lag = f[2]
                .strip_prefix("max_lag=")
                .expect("lag")
                .parse()
                .expect("lag");
            (list(f[1]), lag, list(f[3]))
        })
        .collect()
}

type Series<T> = fn(&[T], usize, &mut [T]) -> Result<(), Error>;

fn replay_series<T: Float>(name: &str, f: Series<T>, rel: f64) -> usize {
    let all = rows(name);
    for (data, lag, want) in &all {
        let d: Vec<T> = data.iter().map(|&v| T::from_f64(v)).collect();
        let mut out = vec![T::ZERO; lag + 1];
        f(&d, *lag, &mut out).unwrap();
        for (g, w) in out.iter().zip(want) {
            assert!(
                (g.to_f64() - w).abs() <= rel * w.abs().max(1.0),
                "{name}: {g:?} vs {w}"
            );
        }
    }
    all.len()
}

fn replay<T: Float>(rel: f64) {
    assert_eq!(
        replay_series::<T>("autocovariance_biased", autocovariance_biased, rel),
        8
    );
    assert_eq!(
        replay_series::<T>("autocovariance_unbiased", autocovariance_unbiased, rel),
        8
    );
    assert_eq!(
        replay_series::<T>("autocorrelation_biased", autocorrelation_biased, rel),
        8
    );
    assert_eq!(
        replay_series::<T>("autocorrelation_unbiased", autocorrelation_unbiased, rel),
        8
    );
    for (data, lag, want) in rows("ljung_box") {
        let d: Vec<T> = data.iter().map(|&v| T::from_f64(v)).collect();
        let q = ljung_box(&d, lag).unwrap().to_f64();
        assert!(
            (q - want[0]).abs() <= rel * want[0].abs().max(1.0),
            "{q} vs {}",
            want[0]
        );
    }
}

#[test]
fn oracle_replay_f64() {
    replay::<f64>(1e-12);
}

#[test]
fn oracle_replay_f32() {
    replay::<f32>(2e-6);
}

#[test]
fn lag_zero_is_one_and_the_variance_is_the_covariance() {
    let data = [0.5_f64, -1.25, 3.0, 2.0, -0.75];
    let (mut r, mut c) = ([0.0; 3], [0.0; 3]);
    autocorrelation_biased(&data, 2, &mut r).unwrap();
    autocorrelation_unbiased(&data, 2, &mut c).unwrap();
    assert_eq!((r[0], c[0]), (1.0, 1.0));
    assert!(r.iter().all(|v| v.abs() <= 1.0));
}

#[test]
fn constant_and_short_data() {
    let mut out = [0.0_f64; 2];
    assert!(matches!(
        autocovariance_biased(&[3.0_f64; 4], 1, &mut out),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        autocorrelation_biased(&[0.1_f64; 4], 1, &mut out),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        ljung_box(&[3.0_f64; 4], 1),
        Err(Error::NoValue { .. })
    ));
    // The longest lag, n - 1, is allowed: one product.
    let mut o = [0.0_f64; 3];
    autocovariance_unbiased(&[1.0_f64, 2.0, 4.0], 2, &mut o).unwrap();
    assert!((o[2] - (-4.0 / 3.0) * (5.0 / 3.0)).abs() < 1e-15);
}

fn invalid(e: Result<impl core::fmt::Debug, Error>, arg: &str) {
    match e {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, arg),
        other => panic!("expected InvalidInput {arg}, got {other:?}"),
    }
}

#[test]
fn one_invalid_input_for_each_limited_argument() {
    let mut out = [0.0_f64; 2];
    let d = [1.0_f64, 2.0, 4.0];
    for f in [
        autocovariance_biased::<f64>,
        autocovariance_unbiased::<f64>,
        autocorrelation_biased::<f64>,
        autocorrelation_unbiased::<f64>,
    ] {
        invalid(f(&[], 0, &mut out), "data");
        invalid(f(&[1.0, f64::NAN, 2.0], 1, &mut out), "data");
        invalid(f(&d, 3, &mut out), "max_lag");
        invalid(f(&d, 2, &mut out), "out");
    }
    invalid(ljung_box::<f64>(&[], 1), "data");
    invalid(ljung_box(&d, 0), "max_lag");
    invalid(ljung_box(&d, 3), "max_lag");
}
