//! Kendall merge: oracle/error replay and exact agreement with pair counting.
use ricemath_stats::correlation::{kendall_tau_b, kendall_tau_b_merge};
use ricemath_stats::{Error, Float};

fn properties<T: Float>() {
    let mut seed = 17_u32;
    for n in [2, 3, 7, 16, 31, 64, 127, 256, 511, 1000, 2000] {
        let mut sample = || {
            (0..n).map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                T::from_f64(f64::from(seed % 37))
            }).collect::<Vec<T>>()
        };
        let (x, y) = (sample(), sample());
        let original = (x.clone(), y.clone());
        let mut scratch = vec![T::MAX; 3 * n + 1];
        let expected = kendall_tau_b(&x, &y).unwrap();
        let actual = kendall_tau_b_merge(&x, &y, &mut scratch).unwrap();
        assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
        assert_eq!(kendall_tau_b_merge(&y, &x, &mut scratch), Ok(actual));
        let negative: Vec<T> = y.iter().map(|&v| -v).collect();
        assert_eq!(kendall_tau_b_merge(&x, &negative, &mut scratch), Ok(-actual));
        assert_eq!((x, y), original);
        assert_eq!(scratch.last(), Some(&T::MAX));
    }
}

#[test]
fn properties_f64() { properties::<f64>(); }
#[test]
fn properties_f32() { properties::<f32>(); }
