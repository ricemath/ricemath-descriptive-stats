//! Two-sample Hodges-Lehmann shift: exact oracle replay, errors and properties.
use ricemath_descriptive_stats::location::hodges_lehmann_shift;
use ricemath_descriptive_stats::order::median;
use ricemath_descriptive_stats::{Error, Float};

fn numbers<T: Float>(text: &str) -> Vec<T> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn replay<T: Float>(table: &str) -> usize {
    let mut count = 0;
    for row in table.lines().filter(|line| !line.starts_with('#')) {
        let f: Vec<_> = row.split('\t').collect();
        assert_eq!(f.len(), 9);
        assert_eq!(f[0], "hodges_lehmann_shift");
        let (x, y) = (numbers::<T>(f[1]), numbers::<T>(f[2]));
        let scratch_len: usize = f[3].parse().unwrap();
        let (x_before, y_before) = (x.clone(), y.clone());
        let result = hodges_lehmann_shift(&x, &y, &mut vec![T::ZERO; scratch_len]);
        for (actual, original) in x.iter().zip(&x_before) {
            assert!(actual == original || (actual.is_nan() && original.is_nan()));
        }
        for (actual, original) in y.iter().zip(&y_before) {
            assert!(actual == original || (actual.is_nan() && original.is_nan()));
        }
        if f[4] == "-" {
            let actual = result.unwrap().to_f64();
            let oracle: f64 = f[5].parse().unwrap();
            let scale: f64 = f[6].parse().unwrap();
            let k: f64 = f[7].parse().unwrap();
            assert!(
                (actual - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
                "{row}"
            );
            if f[8] != "-" {
                assert!(
                    (actual - f[8].parse::<f64>().unwrap()).abs() <= 1e-6 * scale,
                    "{row}"
                );
            }
        } else {
            let expected = f[4];
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(format!("InvalidInput:{name}"), expected, "{row}");
                }
                Err(Error::NoValue { .. }) => assert_eq!(expected, "NoValue", "{row}"),
                _ => panic!("expected {expected}: {row}"),
            }
        }
        count += 1;
    }
    count
}

#[test]
fn oracle_and_errors_f64() {
    assert_eq!(replay::<f64>(include_str!("data/hl_shift.tsv")), 15);
}
#[test]
fn oracle_and_errors_f32() {
    assert_eq!(replay::<f32>(include_str!("data/hl_shift_f32.tsv")), 15);
}

fn properties<T: Float>() {
    let x = [1.0, 4.0, 7.0].map(T::from_f64);
    let y = [0.0, 2.0].map(T::from_f64);
    let mut scratch = [T::ZERO; 6];
    let base = hodges_lehmann_shift(&x, &y, &mut scratch).unwrap();
    let mut reversed = [T::ZERO; 6];
    assert_eq!(hodges_lehmann_shift(&y, &x, &mut reversed).unwrap(), -base);
    let shifted = x.map(|v| v + T::from_f64(5.0));
    assert_eq!(
        hodges_lehmann_shift(&shifted, &y, &mut scratch).unwrap(),
        base + T::from_f64(5.0)
    );
    assert_eq!(hodges_lehmann_shift(&x, &x, &mut [T::ZERO; 9]), Ok(T::ZERO));
    assert_eq!(
        hodges_lehmann_shift(&x, &[T::ZERO], &mut [T::ZERO; 3]),
        median(&mut x.to_vec())
    );
}

#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}
