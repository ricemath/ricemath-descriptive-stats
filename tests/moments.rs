//! Replay routes O and X and independent moment properties (route P).
mod common;
use common::Out;
use ricemath_descriptive_stats::moments::{
    kurtosis, mean, skewness, variance, weighted_mean, weighted_variance,
};
use ricemath_descriptive_stats::{Bias, Error};

macro_rules! replay {
    ($name:ident, $t:ty, $f:ident, $rows:expr, $errors:expr, $call:expr) => {
        #[test]
        fn $name() {
            assert_eq!(
                common::replay::<$t, _>(stringify!($f), $call),
                ($rows, $errors)
            );
        }
    };
}
replay!(mean_f64, f64, mean, 17, 3, |x, _, _| mean(x)
    .map(Out::Value));
replay!(mean_f32, f32, mean, 17, 4, |x, _, _| mean(x)
    .map(Out::Value));
replay!(variance_f64, f64, variance, 32, 9, |x, _, a| variance(
    x,
    common::bias(a[0])
)
.map(Out::Value));
replay!(variance_f32, f32, variance, 34, 9, |x, _, a| variance(
    x,
    common::bias(a[0])
)
.map(Out::Value));
replay!(skewness_f64, f64, skewness, 34, 11, |x, _, a| skewness(
    x,
    common::bias(a[0])
)
.map(Out::Value));
replay!(skewness_f32, f32, skewness, 34, 17, |x, _, a| skewness(
    x,
    common::bias(a[0])
)
.map(Out::Value));
replay!(kurtosis_f64, f64, kurtosis, 34, 12, |x, _, a| kurtosis(
    x,
    common::bias(a[0])
)
.map(Out::Value));
replay!(kurtosis_f32, f32, kurtosis, 34, 18, |x, _, a| kurtosis(
    x,
    common::bias(a[0])
)
.map(Out::Value));
replay!(weighted_mean_f64, f64, weighted_mean, 7, 4, |x, y, _| {
    weighted_mean(x, y).map(Out::Value)
});
replay!(weighted_mean_f32, f32, weighted_mean, 7, 4, |x, y, _| {
    weighted_mean(x, y).map(Out::Value)
});
replay!(
    weighted_variance_f64,
    f64,
    weighted_variance,
    7,
    4,
    |x, y, _| weighted_variance(x, y).map(Out::Value)
);
replay!(
    weighted_variance_f32,
    f32,
    weighted_variance,
    7,
    4,
    |x, y, _| weighted_variance(x, y).map(Out::Value)
);

fn close(a: Result<f64, Error>, b: Result<f64, Error>, relative: f64, absolute: f64) {
    let (a, b) = (a.unwrap_or(f64::NAN), b.unwrap_or(f64::NAN));
    assert!((a - b).abs() <= absolute + relative * b.abs(), "{a} != {b}");
}

#[test]
fn shift_and_scale() {
    let x = [1.5, 2.0, 7.25, 3.0, 4.5, 11.0];
    let shifted = x.map(|v| v + 1000.0);
    let scaled = x.map(|v| -2.0 * v);
    close(mean(&shifted), mean(&x).map(|v| v + 1000.0), 1e-14, 0.0);
    for bias in [Bias::Biased, Bias::Corrected] {
        close(variance(&shifted, bias), variance(&x, bias), 1e-12, 0.0);
        close(skewness(&shifted, bias), skewness(&x, bias), 0.0, 1e-10);
        close(kurtosis(&shifted, bias), kurtosis(&x, bias), 0.0, 1e-10);
        close(
            variance(&scaled, bias),
            variance(&x, bias).map(|v| 4.0 * v),
            1e-14,
            0.0,
        );
        close(
            skewness(&scaled, bias),
            skewness(&x, bias).map(|v| -v),
            0.0,
            1e-10,
        );
        close(kurtosis(&scaled, bias), kurtosis(&x, bias), 0.0, 1e-10);
    }
}

#[test]
fn integer_weights_and_permutation() {
    let x = [1.5, 4.0, 9.0];
    let w = [1.0, 3.0, 2.0];
    let repeated = [1.5, 4.0, 4.0, 4.0, 9.0, 9.0];
    close(weighted_mean(&x, &w), mean(&repeated), 1e-14, 0.0);
    close(
        weighted_variance(&x, &w),
        variance(&repeated, Bias::Biased),
        1e-14,
        0.0,
    );
    let y = [9.0, 1.5, 4.0];
    let weights = [2.0, 1.0, 3.0];
    let bound = 4.0 * f64::EPSILON;
    close(mean(&x), mean(&y), bound, 0.0);
    close(
        weighted_mean(&x, &w),
        weighted_mean(&y, &weights),
        bound,
        0.0,
    );
    close(
        weighted_variance(&x, &w),
        weighted_variance(&y, &weights),
        bound,
        0.0,
    );
    for bias in [Bias::Biased, Bias::Corrected] {
        let x = [1.5, 2.0, 7.25, 3.0, 4.5, 11.0];
        let y = [11.0, 3.0, 2.0, 7.25, 1.5, 4.5];
        close(variance(&x, bias), variance(&y, bias), bound, 0.0);
        close(skewness(&x, bias), skewness(&y, bias), bound, 0.0);
        close(kurtosis(&x, bias), kurtosis(&y, bias), bound, 0.0);
    }
}

#[test]
fn constant_and_invalid_inputs() {
    for bias in [Bias::Biased, Bias::Corrected] {
        assert_eq!(variance(&[0.1; 7], bias), Ok(0.0));
        assert!(matches!(
            skewness(&[0.1; 7], bias),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            kurtosis(&[0.1; 7], bias),
            Err(Error::NoValue { .. })
        ));
    }
    assert!(matches!(
        kurtosis(&[1.0, 2.0, 3.0], Bias::Corrected),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        weighted_mean(&[1.0, 2.0], &[1.0]),
        Err(Error::InvalidInput {
            name: "weights",
            ..
        })
    ));
    assert!(matches!(
        weighted_variance(&[1.0, 2.0], &[1.0]),
        Err(Error::InvalidInput {
            name: "weights",
            ..
        })
    ));
}
