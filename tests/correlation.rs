//! Replay routes O/X and route P properties for correlation coefficients.
mod common;
use common::Out;
use ricemath_descriptive_stats::correlation::{kendall_tau_b, pearson, spearman};
use ricemath_descriptive_stats::{Error, Float};

#[test]
fn pearson_f64() {
    assert_eq!(
        common::replay::<f64, _>("pearson", |x, y, _| pearson(x, y).map(Out::Value)),
        (10, 4)
    );
}
#[test]
fn pearson_f32() {
    assert_eq!(
        common::replay::<f32, _>("pearson", |x, y, _| pearson(x, y).map(Out::Value)),
        (10, 5)
    );
}
#[test]
fn spearman_f64() {
    assert_eq!(
        common::replay::<f64, _>("spearman", |x, y, _| spearman(
            x,
            y,
            &mut vec![0.0; 3 * x.len()]
        )
        .map(Out::Value)),
        (10, 4)
    );
}
#[test]
fn spearman_f32() {
    assert_eq!(
        common::replay::<f32, _>("spearman", |x, y, _| spearman(
            x,
            y,
            &mut vec![0.0; 3 * x.len()]
        )
        .map(Out::Value)),
        (10, 5)
    );
}
#[test]
fn kendall_f64() {
    assert_eq!(
        common::replay::<f64, _>("kendall_tau_b", |x, y, _| kendall_tau_b(x, y)
            .map(Out::Value)),
        (10, 4)
    );
}
#[test]
fn kendall_f32() {
    assert_eq!(
        common::replay::<f32, _>("kendall_tau_b", |x, y, _| kendall_tau_b(x, y)
            .map(Out::Value)),
        (10, 5)
    );
}

fn coefficients<T: Float>(x: &[T], y: &[T]) -> Result<[T; 3], Error> {
    Ok([
        pearson(x, y)?,
        spearman(x, y, &mut vec![T::ZERO; 3 * x.len()])?,
        kendall_tau_b(x, y)?,
    ])
}

fn properties<T: Float>() -> Result<(), Error> {
    let x = [1.0, 4.0, 2.5, 8.0, 5.0, 3.0].map(T::from_f64);
    let y = [2.0, 3.5, 1.0, 9.0, 4.0, 4.0].map(T::from_f64);
    let original = coefficients(&x, &y)?;
    let reverse = coefficients(&y, &x)?;
    let shifted = coefficients(&x, &y.map(|v| T::from_f64(3.0) * v + T::from_f64(7.0)))?;
    let negative = coefficients(&x, &y.map(|v| -T::TWO * v))?;
    let perfect = coefficients(&x, &x.map(|v| T::TWO * v + T::ONE))?;
    let permutation = [3, 0, 5, 1, 4, 2];
    let px = permutation.map(|i| x[i]);
    let py = permutation.map(|i| y[i]);
    let permuted = coefficients(&px, &py)?;
    for (i, &r) in original.iter().enumerate() {
        let symmetry_bound = if i == 0 { T::TWO * T::EPSILON } else { T::ZERO };
        assert!((r - reverse[i]).abs() <= symmetry_bound);
        assert!((r - shifted[i]).abs() <= T::from_f64(4.0) * T::EPSILON);
        assert!((r + negative[i]).abs() <= T::from_f64(4.0) * T::EPSILON);
        assert!((r - permuted[i]).abs() <= symmetry_bound);
        let perfect_bound = if i == 0 {
            T::from_f64(4.0) * T::EPSILON
        } else {
            T::ZERO
        };
        assert!((perfect[i] - T::ONE).abs() <= perfect_bound);
    }
    for results in [original, reverse, shifted, negative, perfect, permuted] {
        assert!(results.iter().all(|&r| r >= -T::ONE && r <= T::ONE));
    }
    Ok(())
}

fn validation<T: Float>() {
    let x = [1.0, 4.0, 2.5, 8.0, 5.0, 3.0].map(T::from_f64);
    let y = [2.0, 3.5, 1.0, 9.0, 4.0, 4.0].map(T::from_f64);
    for f in [pearson::<T>, kendall_tau_b::<T>] {
        assert!(matches!(f(&x, &[T::ONE; 6]), Err(Error::NoValue { .. })));
        assert!(matches!(
            f(&x, &y[..5]),
            Err(Error::InvalidInput { name: "y", .. })
        ));
        assert!(matches!(
            f(&[T::ONE], &[T::ONE]),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    let mut scratch = [T::ZERO; 18];
    assert!(matches!(
        spearman(&x, &[T::ONE; 6], &mut scratch),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        spearman(&x, &y[..5], &mut scratch),
        Err(Error::InvalidInput { name: "y", .. })
    ));
    assert!(matches!(
        spearman(&[T::ONE], &[T::ONE], &mut scratch),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        spearman(&x, &y, &mut scratch[..17]),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
}

#[test]
fn properties_f64() -> Result<(), Error> {
    properties::<f64>()
}
#[test]
fn properties_f32() -> Result<(), Error> {
    properties::<f32>()
}

#[test]
fn input_validation() {
    validation::<f64>();
    validation::<f32>();
    // The pair-count limit is checked before entering the quadratic loop.
    let x = vec![1.0_f32; 5794];
    assert!(matches!(
        kendall_tau_b(&x, &x),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

fn normalization<T: Float>() {
    for n in 2..=12 {
        let x: Vec<T> = (0..n).map(|i| T::from_f64(f64::from(i))).collect();
        let y: Vec<T> = x.iter().map(|&v| T::TWO * v + T::ONE).collect();
        assert_eq!(
            spearman(&x, &y, &mut vec![T::ZERO; 3 * x.len()]),
            Ok(T::ONE)
        );
        assert_eq!(kendall_tau_b(&x, &y), Ok(T::ONE));
        let negative: Vec<T> = y.iter().map(|&v| -v).collect();
        assert_eq!(
            spearman(&x, &negative, &mut vec![T::ZERO; 3 * x.len()]),
            Ok(-T::ONE)
        );
        assert_eq!(kendall_tau_b(&x, &negative), Ok(-T::ONE));
    }
}

#[test]
fn identical_rank_normalization() {
    normalization::<f64>();
    normalization::<f32>();
}
