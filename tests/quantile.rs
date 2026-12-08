//! Sample quantiles and the interquartile range: the replay of every fixture row (routes O
//! and X) and the route P properties.

mod common;

use common::Out;
use ricemath_descriptive_stats::quantile::{iqr, quantile, quantile_sorted};
use ricemath_descriptive_stats::{Error, Float, QuantileType};

const DATA: [f64; 8] = [3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0];

fn replay_quantile<T: Float>() -> (usize, usize) {
    common::replay::<T, _>("quantile", |x, _, a| {
        quantile(&mut x.to_vec(), a[0], common::quantile_type(a[1])).map(Out::Value)
    })
}

fn replay_sorted<T: Float>() -> (usize, usize) {
    common::replay::<T, _>("quantile_sorted", |x, _, a| {
        quantile_sorted(x, a[0], common::quantile_type(a[1])).map(Out::Value)
    })
}

fn replay_iqr<T: Float>() -> (usize, usize) {
    common::replay::<T, _>("iqr", |x, _, a| {
        iqr(&mut x.to_vec(), common::quantile_type(a[0])).map(Out::Value)
    })
}

#[test]
fn quantile_f64() {
    assert_eq!(replay_quantile::<f64>(), (1060, 7));
}

#[test]
fn quantile_f32() {
    assert_eq!(replay_quantile::<f32>(), (1060, 124));
}

#[test]
fn quantile_sorted_f64() {
    assert_eq!(replay_sorted::<f64>(), (593, 8));
}

#[test]
fn quantile_sorted_f32() {
    assert_eq!(replay_sorted::<f32>(), (593, 8));
}

#[test]
fn iqr_f64() {
    assert_eq!(replay_iqr::<f64>(), (84, 12));
}

#[test]
fn iqr_f32() {
    assert_eq!(replay_iqr::<f32>(), (84, 12));
}

fn types() -> impl Iterator<Item = QuantileType> {
    (1..=9).filter_map(QuantileType::from_number)
}

fn q(data: &[f64], p: f64, kind: QuantileType) -> f64 {
    quantile(&mut data.to_vec(), p, kind).unwrap()
}

#[test]
fn monotone_in_p_with_minimum_and_maximum_at_the_ends() {
    assert_eq!(types().count(), 9);
    for kind in types() {
        let values: Vec<f64> = (0..=20)
            .map(|i| q(&DATA, f64::from(i) / 20.0, kind))
            .collect();
        assert!(values.windows(2).all(|w| w[0] <= w[1]), "{kind:?}");
        assert_eq!(q(&DATA, 0.0, kind), 1.0, "{kind:?}");
        assert_eq!(q(&DATA, 1.0, kind), 9.0, "{kind:?}");
    }
}

#[test]
fn unsorted_form_equals_sorted_form() {
    let mut sorted = DATA.to_vec();
    sorted.sort_by(f64::total_cmp);
    for kind in types() {
        for i in 0..=20 {
            let p = f64::from(i) / 20.0;
            assert_eq!(Ok(q(&DATA, p, kind)), quantile_sorted(&sorted, p, kind));
        }
    }
}

#[test]
fn shift_and_scale() {
    let moved: Vec<f64> = DATA.iter().map(|x| 10.0 + 4.0 * x).collect();
    let want = 10.0 + 4.0 * q(&DATA, 0.37, QuantileType::Type7);
    let got = q(&moved, 0.37, QuantileType::Type7);
    assert!((got - want).abs() <= 1e-14 * want.abs(), "{got} {want}");
}

#[test]
fn iqr_is_not_changed_by_a_shift() {
    let moved: Vec<f64> = DATA.iter().map(|x| x + 100.0).collect();
    for kind in types() {
        let a = iqr(&mut DATA.to_vec(), kind).unwrap();
        let b = iqr(&mut moved.clone(), kind).unwrap();
        assert!((a - b).abs() <= 1e-12, "{kind:?}: {a} {b}");
    }
}

#[test]
fn type_1_jumps_by_the_exact_product() {
    let data: Vec<f64> = (1..=10).map(f64::from).collect();
    assert_eq!(q(&data, 0.1, QuantileType::Type1), 2.0);
    assert_eq!(q(&data, 0.3, QuantileType::Type1), 3.0);
}

#[test]
fn input_errors_name_the_argument() {
    assert!(matches!(
        quantile_sorted(&DATA, 0.5, QuantileType::Type7),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        quantile(&mut DATA.to_vec(), 1.5, QuantileType::Type7),
        Err(Error::InvalidInput { name: "p", .. })
    ));
}
