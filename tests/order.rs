//! The order statistics of the seed (`sort_values`, `median`, `rank`): the replay of every
//! fixture row and the route P properties.

mod common;

use common::Out;
use ricemath_descriptive_stats::order::{median, rank, sort_values};
use ricemath_descriptive_stats::{Error, Float, TieMethod};

fn replay<T: Float>() -> [(usize, usize); 3] {
    let sorted = common::replay::<T, _>("sort_values", |x, _, _| {
        let mut v = x.to_vec();
        sort_values(&mut v).map(|()| Out::from(v))
    });
    let med = common::replay::<T, _>("median", |x, _, _| median(&mut x.to_vec()).map(Out::Value));
    let ranks = common::replay::<T, _>("rank", |x, _, a| {
        let mut order = vec![0_usize; x.len()];
        let mut out = vec![T::ZERO; x.len()];
        rank(x, common::tie(a[0]), &mut order, &mut out).map(|()| Out::from(out))
    });
    [sorted, med, ranks]
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), [(112, 2), (15, 3), (265, 15)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), [(108, 3), (15, 5), (265, 15)]);
}

#[test]
fn shift_scale_and_permutation() {
    let data = [4.5_f64, -2.0, 7.25, 0.5, 3.0, 3.0];
    let m = median(&mut data.to_vec()).unwrap();
    let moved: Vec<f64> = data.iter().map(|v| 10.0 + 4.0 * v).collect();
    assert_eq!(median(&mut moved.clone()).unwrap(), 10.0 + 4.0 * m);
    let mut reversed = data.to_vec();
    reversed.reverse();
    assert_eq!(median(&mut reversed).unwrap(), m);
    let (mut order, mut a, mut b) = ([0; 6], [0.0; 6], [0.0; 6]);
    rank(&data, TieMethod::Average, &mut order, &mut a).unwrap();
    rank(&moved, TieMethod::Average, &mut order, &mut b).unwrap();
    assert_eq!(a, b);
    // The average ranks sum to n (n + 1) / 2.
    assert_eq!(a.iter().sum::<f64>(), 21.0);
}

#[test]
fn errors_name_the_argument() {
    assert!(matches!(
        median::<f64>(&mut []),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    let mut out = [0.0_f32; 3];
    assert!(matches!(
        rank(
            &[1.0_f32, 2.0, 3.0],
            TieMethod::Min,
            &mut [0; 3],
            &mut out[..2]
        ),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    let mut v = [1.0_f64, f64::NEG_INFINITY];
    assert!(sort_values(&mut v).is_err());
}
