//! Corrected weighted variances: exact oracle replay and independent properties.
use ricemath_descriptive_stats::moments::{
    variance, weighted_variance, weighted_variance_frequency, weighted_variance_reliability,
};
use ricemath_descriptive_stats::{Bias, Error, Float};

fn numbers<T: Float>(text: &str) -> Vec<T> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap_or(f64::NAN)))
        .collect()
}

fn replay<T: Float>(table: &str) {
    let (mut counts, mut errors, mut external) = ([0; 2], [0; 2], [0; 2]);
    for row in table.lines().filter(|row| !row.starts_with('#')) {
        let mut fields = row.split('\t');
        let function = fields.next().unwrap_or("");
        let data = numbers::<T>(fields.next().unwrap_or(""));
        let weights = numbers::<T>(fields.next().unwrap_or(""));
        let error = fields.next().unwrap_or("");
        let oracle = fields
            .next()
            .unwrap_or("")
            .parse::<f64>()
            .unwrap_or(f64::NAN);
        let scale = fields
            .next()
            .unwrap_or("")
            .parse::<f64>()
            .unwrap_or(f64::NAN);
        let k = fields
            .next()
            .unwrap_or("")
            .parse::<f64>()
            .unwrap_or(f64::NAN);
        let coarse = fields.next().unwrap_or("-");
        assert!(fields.next().is_none(), "{row}");
        let (result, count, failures, x_count) = match function {
            "weighted_variance_frequency" => (
                weighted_variance_frequency(&data, &weights),
                &mut counts[0],
                &mut errors[0],
                &mut external[0],
            ),
            "weighted_variance_reliability" => (
                weighted_variance_reliability(&data, &weights),
                &mut counts[1],
                &mut errors[1],
                &mut external[1],
            ),
            _ => {
                assert_eq!(
                    function, "weighted_variance_reliability",
                    "unknown function"
                );
                continue;
            }
        };
        *count += 1;
        if error == "-" {
            let actual = result.unwrap_or(T::NAN).to_f64();
            assert!(
                (actual - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
                "{row}: {actual}"
            );
            if coarse != "-" {
                *x_count += 1;
                let x = coarse.parse::<f64>().unwrap_or(f64::NAN);
                assert!((x - oracle).abs() <= 1e-6 * scale, "{row}");
            }
        } else {
            *failures += 1;
            let actual = match result {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".to_owned(),
                _ => "unexpected result".to_owned(),
            };
            assert_eq!(actual, error, "{row}");
        }
    }
    assert_eq!(counts, [22, 22]);
    assert_eq!(errors, [11, 11]);
    assert!(external.into_iter().all(|n| n >= 6));
}

fn close<T: Float>(a: Result<T, Error>, b: Result<T, Error>) {
    let (a, b) = (a.unwrap_or(T::NAN), b.unwrap_or(T::NAN));
    assert!(
        (a - b).abs() <= T::from_f64(64.0) * T::EPSILON * b.abs(),
        "{a} != {b}"
    );
}

fn properties<T: Float>() {
    let x = [1.5, 4.0, 9.0].map(T::from_f64);
    let w = [1.0, 3.0, 2.0].map(T::from_f64);
    let repeated = [1.5, 4.0, 4.0, 4.0, 9.0, 9.0].map(T::from_f64);
    close(
        weighted_variance_frequency(&x, &w),
        variance(&repeated, Bias::Corrected),
    );
    close(
        weighted_variance_reliability(&x, &[T::TWO; 3]),
        variance(&x, Bias::Corrected),
    );
    close(
        weighted_variance_reliability(&x, &w),
        weighted_variance_reliability(&x, &w.map(|v| v * T::from_f64(4.0))),
    );
    let total = w.iter().fold(T::ZERO, |s, &v| s + v);
    let squares = w.iter().fold(T::ZERO, |s, &v| s + v * v);
    let biased = weighted_variance(&x, &w);
    close(
        weighted_variance_frequency(&x, &w),
        biased.map(|v| v * total / (total - T::ONE)),
    );
    close(
        weighted_variance_reliability(&x, &w),
        biased.map(|v| v * total / (total - squares / total)),
    );
}

#[test]
fn oracle_and_errors_f64() {
    replay::<f64>(include_str!("data/weighted_variance.tsv"));
}
#[test]
fn oracle_and_errors_f32() {
    replay::<f32>(include_str!("data/weighted_variance_f32.tsv"));
}
#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}
