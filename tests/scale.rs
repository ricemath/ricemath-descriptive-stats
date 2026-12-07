//! Replay and property checks for robust scale estimators.
mod common;
use common::Out;
use ricemath_descriptive_stats::scale::{mad, mad_normal, qn, sn};
use ricemath_descriptive_stats::{Error, MAD_NORMAL};

#[test]
fn mad_f64_replay() {
    assert_eq!(
        common::replay::<f64, _>("mad", |x, _, _| {
            mad(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
        }),
        (17, 3)
    );
}

#[test]
fn mad_f32_replay() {
    assert_eq!(
        common::replay::<f32, _>("mad", |x, _, _| {
            mad(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
        }),
        (17, 5)
    );
}

#[test]
fn mad_normal_f64_replay() {
    assert_eq!(
        common::replay::<f64, _>("mad_normal", |x, _, _| {
            mad_normal(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
        }),
        (17, 3)
    );
}

#[test]
fn mad_normal_f32_replay() {
    assert_eq!(
        common::replay::<f32, _>("mad_normal", |x, _, _| {
            mad_normal(&mut x.to_vec(), &mut vec![0.0; x.len()]).map(Out::Value)
        }),
        (17, 5)
    );
}

#[test]
fn sn_f64_replay() {
    assert_eq!(
        common::replay::<f64, _>("sn", |x, _, _| {
            sn(x, &mut vec![0.0; 2 * x.len()]).map(Out::Value)
        }),
        (17, 4)
    );
}

#[test]
fn sn_f32_replay() {
    assert_eq!(
        common::replay::<f32, _>("sn", |x, _, _| {
            sn(x, &mut vec![0.0; 2 * x.len()]).map(Out::Value)
        }),
        (17, 6)
    );
}

#[test]
fn qn_f64_replay() {
    assert_eq!(
        common::replay::<f64, _>("qn", |x, _, _| {
            qn(x, &mut vec![0.0; x.len() * x.len().saturating_sub(1) / 2]).map(Out::Value)
        }),
        (17, 5)
    );
}

#[test]
fn qn_f32_replay() {
    assert_eq!(
        common::replay::<f32, _>("qn", |x, _, _| {
            qn(x, &mut vec![0.0; x.len() * x.len().saturating_sub(1) / 2]).map(Out::Value)
        }),
        (17, 6)
    );
}

// Evaluates all four estimators with independent caller buffers.
fn scales(data: &[f64]) -> [f64; 4] {
    let n = data.len();
    [
        mad(&mut data.to_vec(), &mut vec![0.0; n]).unwrap_or(f64::NAN),
        mad_normal(&mut data.to_vec(), &mut vec![0.0; n]).unwrap_or(f64::NAN),
        sn(data, &mut vec![0.0; 2 * n]).unwrap_or(f64::NAN),
        qn(data, &mut vec![0.0; n * (n - 1) / 2]).unwrap_or(f64::NAN),
    ]
}

#[test]
fn shift_invariance() {
    let data = [2.0, 9.0, 4.0, 1.0, 7.0, 3.0];
    let shifted = data.map(|x| x + 1000.0);
    for (before, after) in scales(&data).into_iter().zip(scales(&shifted)) {
        assert!((after - before).abs() <= 1e-12 * before);
    }
}

#[test]
fn negative_scale_equivariance() {
    let data = [2.0, 9.0, 4.0, 1.0, 7.0, 3.0];
    let scaled = data.map(|x| -3.0 * x);
    for (before, after) in scales(&data).into_iter().zip(scales(&scaled)) {
        assert!((after - 3.0 * before).abs() <= 1e-14 * 3.0 * before);
    }
}

#[test]
fn permutation_invariance() {
    assert_eq!(
        scales(&[2.0, 9.0, 4.0, 1.0, 7.0, 3.0]),
        scales(&[7.0, 3.0, 1.0, 4.0, 9.0, 2.0])
    );
}

#[test]
fn single_outlier_has_bounded_effect() {
    let before = scales(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
    let after = scales(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 1e9]);
    for (a, b) in before.into_iter().zip(after) {
        assert!(b < 2.0 * a && a < 2.0 * b);
    }
}

#[test]
fn normal_mad_uses_public_constant() {
    let mut data = [2.0, 9.0, 4.0, 1.0, 7.0, 3.0];
    let raw = mad(&mut data, &mut [0.0; 6]).unwrap_or(f64::NAN);
    let normal = mad_normal(&mut data, &mut [0.0; 6]).unwrap_or(f64::NAN);
    let expected = raw * MAD_NORMAL;
    assert!((normal - expected).abs() <= 2.0 * f64::EPSILON * expected);
}

#[test]
fn input_errors_precede_scratch_errors() {
    for result in [sn(&[1.0_f64], &mut []), qn(&[1.0_f64], &mut [])] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "data", .. })
        ));
    }
    for result in [
        mad(&mut [f64::NAN], &mut []),
        mad_normal(&mut [f64::INFINITY], &mut []),
        sn(&[1.0, f64::NAN], &mut []),
        qn(&[f64::INFINITY, 1.0], &mut []),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput { name: "data", .. })
        ));
    }
    for result in [
        mad(&mut [1.0_f64, 2.0], &mut [0.0; 1]),
        mad_normal(&mut [1.0_f64, 2.0], &mut [0.0; 1]),
        sn(&[1.0_f64, 2.0], &mut [0.0; 3]),
        qn(&[1.0_f64, 2.0], &mut []),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput {
                name: "scratch",
                ..
            })
        ));
    }
}

#[test]
fn scratch_suffix_and_data_mutation() {
    let mut data = [9.0_f64, 1.0, 4.0];
    let mut scratch = [99.0; 7];
    assert!(mad(&mut data, &mut scratch).is_ok());
    assert_eq!(data, [1.0, 4.0, 9.0]);
    assert_eq!(scratch.get(3..), Some([99.0; 4].as_slice()));
    let original = [9.0_f64, 1.0, 4.0];
    for result in [sn(&original, &mut scratch), qn(&original, &mut scratch)] {
        assert!(result.is_ok());
    }
    assert_eq!(data, [1.0, 4.0, 9.0]);
    assert_eq!(original, [9.0, 1.0, 4.0]);
    assert_eq!(scratch.last(), Some(&99.0));
}

#[test]
fn overflowing_outlier_distance_preserves_finite_mad() {
    for mut data in [
        [-f64::MAX, f64::MAX, f64::MAX],
        [f64::MAX, -f64::MAX, -f64::MAX],
    ] {
        assert_eq!(mad(&mut data, &mut [0.0; 3]), Ok(0.0));
        assert_eq!(mad_normal(&mut data, &mut [0.0; 3]), Ok(0.0));
    }
    assert_eq!(
        mad(&mut [-f32::MAX, f32::MAX, f32::MAX], &mut [0.0; 3]),
        Ok(0.0)
    );
}

#[test]
fn overflowing_selected_scale_is_no_value() {
    for result in [
        sn(&[-f64::MAX, f64::MAX], &mut [0.0; 4]),
        qn(&[-f64::MAX, f64::MAX], &mut [0.0; 1]),
        mad_normal(&mut [-f64::MAX, f64::MAX], &mut [0.0; 2]),
    ] {
        assert!(matches!(result, Err(Error::NoValue { .. })));
    }
}
