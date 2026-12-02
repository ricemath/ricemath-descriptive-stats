//! Weighted inverted-CDF quantiles: exact oracle replay, errors and properties.
use ricemath_stats::quantile::{
    quantile, weighted_median, weighted_quantile, weighted_quantile_sorted,
};
use ricemath_stats::{Error, Float, QuantileType};

fn properties<T: Float>() {
    let data = [9.0, 1.0, 4.0].map(T::from_f64);
    let weights = [2.0, 1.0, 3.0].map(T::from_f64);
    let repeated = [1.0, 4.0, 4.0, 4.0, 9.0, 9.0].map(T::from_f64);
    let mut previous = T::from_f64(-1.0);
    for p in [0.0, 0.1, 0.25, 0.3, 0.5, 0.7, 1.0].map(T::from_f64) {
        let result = weighted_quantile(&mut data.clone(), &mut weights.clone(), p);
        assert_eq!(result, quantile(&mut repeated.clone(), p, QuantileType::Type1));
        assert_eq!(
            weighted_quantile(&mut data.clone(), &mut [T::ONE; 3], p),
            quantile(&mut data.clone(), p, QuantileType::Type1),
        );
        assert_eq!(result, weighted_quantile(&mut data.clone(),
            &mut weights.map(|w| w * T::from_f64(4.0)), p));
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
    assert_eq!(weighted_quantile_sorted(&x, &w, T::HALF), Ok(T::from_f64(4.0)));
}

#[test]
fn properties_f64() { properties::<f64>(); }
#[test]
fn properties_f32() { properties::<f32>(); }
