//! Weighted inverted-CDF quantiles: exact oracle replay, errors and properties.
use ricemath_descriptive_stats::quantile::{
    quantile, weighted_median, weighted_quantile, weighted_quantile_sorted,
};
use ricemath_descriptive_stats::{Error, Float, QuantileType};

fn properties<T: Float>() {
    let data = [9.0, 1.0, 4.0].map(T::from_f64);
    let weights = [2.0, 1.0, 3.0].map(T::from_f64);
    let repeated = [1.0, 4.0, 4.0, 4.0, 9.0, 9.0].map(T::from_f64);
    let mut previous = T::from_f64(-1.0);
    for p in [0.0, 0.1, 0.25, 0.3, 0.5, 0.7, 1.0].map(T::from_f64) {
        let result = weighted_quantile(&mut data.clone(), &mut weights.clone(), p);
        assert_eq!(
            result,
            quantile(&mut repeated.clone(), p, QuantileType::Type1)
        );
        assert_eq!(
            weighted_quantile(&mut data.clone(), &mut [T::ONE; 3], p),
            quantile(&mut data.clone(), p, QuantileType::Type1),
        );
        assert_eq!(
            result,
            weighted_quantile(
                &mut data.clone(),
                &mut weights.map(|w| w * T::from_f64(4.0)),
                p
            )
        );
        let mut pairs = (data, weights);
        pairs.0.reverse();
        pairs.1.reverse();
        assert_eq!(result, weighted_quantile(&mut pairs.0, &mut pairs.1, p));
        let current = result.unwrap();
        assert!(current >= previous);
        previous = current;
    }
    let (mut x, mut w) = (data, weights);
    assert_eq!(weighted_median(&mut x, &mut w), Ok(T::from_f64(4.0)));
    assert_eq!(x, [1.0, 4.0, 9.0].map(T::from_f64));
    assert_eq!(w, [1.0, 3.0, 2.0].map(T::from_f64));
    assert_eq!(
        weighted_quantile_sorted(&x, &w, T::HALF),
        Ok(T::from_f64(4.0))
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

fn numbers<T: Float>(text: &str) -> Vec<T> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}

fn replay<T: Float>(table: &str) {
    let (mut counts, mut errors, mut external) = ([0; 3], [0; 3], [0; 3]);
    for row in table.lines().filter(|line| !line.starts_with('#')) {
        let f: Vec<_> = row.split('\t').collect();
        assert_eq!(f.len(), 9);
        let (mut x, mut w) = (numbers::<T>(f[1]), numbers::<T>(f[2]));
        let original = (x.clone(), w.clone());
        let p = T::from_f64(f[3].parse().unwrap());
        let (result, index) = match f[0] {
            "weighted_quantile" => (weighted_quantile(&mut x, &mut w, p), 0),
            "weighted_quantile_sorted" => (weighted_quantile_sorted(&x, &w, p), 1),
            "weighted_median" => (weighted_median(&mut x, &mut w), 2),
            _ => panic!("unknown function"),
        };
        counts[index] += 1;
        if f[4] == "-" {
            let actual = result.unwrap().to_f64();
            let oracle: f64 = f[5].parse().unwrap();
            let scale: f64 = f[6].parse().unwrap();
            let k: f64 = f[7].parse().unwrap();
            assert!(
                (actual - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
                "{row}"
            );
            if oracle == 0.0 {
                assert_eq!(actual.to_bits(), oracle.to_bits(), "{row}");
            }
            if f[8] != "-" {
                external[index] += 1;
                let coarse: f64 = f[8].parse().unwrap();
                assert!((actual - coarse).abs() <= 1e-6 * scale, "{row}");
            }
        } else {
            errors[index] += 1;
            let Err(Error::InvalidInput { name, .. }) = result else {
                panic!("{row}");
            };
            assert_eq!(format!("InvalidInput:{name}"), f[4], "{row}");
            for (before, after) in original.0.iter().zip(&x).chain(original.1.iter().zip(&w)) {
                assert!(
                    before.total_cmp(after).is_eq(),
                    "invalid inputs changed: {row}"
                );
            }
        }
    }
    assert_eq!(counts, [27; 3]);
    assert_eq!(errors, [13, 13, 9]);
    assert!(external.into_iter().all(|n| n >= 10));
}

#[test]
fn oracle_and_errors_f64() {
    replay::<f64>(include_str!("data/weighted_quantile.tsv"));
}
#[test]
fn oracle_and_errors_f32() {
    replay::<f32>(include_str!("data/weighted_quantile_f32.tsv"));
}

#[test]
fn sorted_checks_and_pair_sort_shapes() {
    assert!(matches!(
        weighted_quantile_sorted(&[2.0, 1.0], &[1.0, 1.0], 0.5),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    for n in 1..65 {
        let mut x: Vec<_> = (1..=n).map(f64::from).rev().collect();
        let mut w = x.clone();
        weighted_quantile(&mut x, &mut w, 0.5).unwrap();
        assert_eq!(x, w);
        assert!(x.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
