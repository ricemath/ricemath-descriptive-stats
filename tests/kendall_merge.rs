//! Kendall merge: oracle/error replay and exact agreement with pair counting.
use ricemath_stats::correlation::{kendall_tau_b, kendall_tau_b_merge};
use ricemath_stats::{Error, Float};

fn properties<T: Float>() {
    let mut seed = 17_u32;
    for n in [2, 3, 7, 16, 31, 64, 127, 256, 511, 1000, 2000] {
        let mut sample = || {
            (0..n)
                .map(|_| {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    T::from_f64(f64::from(seed % 37))
                })
                .collect::<Vec<T>>()
        };
        let (x, y) = (sample(), sample());
        let original = (x.clone(), y.clone());
        let mut scratch = vec![T::MAX; 3 * n + 1];
        let expected = kendall_tau_b(&x, &y).unwrap();
        let actual = kendall_tau_b_merge(&x, &y, &mut scratch).unwrap();
        assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
        assert_eq!(kendall_tau_b_merge(&y, &x, &mut scratch), Ok(actual));
        let negative: Vec<T> = y.iter().map(|&v| -v).collect();
        assert_eq!(
            kendall_tau_b_merge(&x, &negative, &mut scratch),
            Ok(-actual)
        );
        assert_eq!((x, y), original);
        assert_eq!(scratch.last(), Some(&T::MAX));
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}

fn replay<T: Float>(table: &str) {
    let (mut successes, mut errors, mut external) = (0, 0, 0);
    for row in table.lines().filter(|row| !row.starts_with('#')) {
        let mut fields = row.split('\t');
        assert_eq!(fields.next(), Some("kendall_tau_b_merge"));
        let mut numbers = || {
            let text = fields.next().unwrap_or("");
            if text == "-" {
                Vec::new()
            } else {
                text.split(',')
                    .map(|v| T::from_f64(v.parse().unwrap_or(f64::NAN)))
                    .collect()
            }
        };
        let (x, y) = (numbers(), numbers());
        let len = fields.next().unwrap_or("").parse::<usize>().unwrap_or(0);
        let error = fields.next().unwrap_or("");
        let mut number = || {
            fields
                .next()
                .unwrap_or("")
                .parse::<f64>()
                .unwrap_or(f64::NAN)
        };
        let (oracle, scale, k, coarse) = (number(), number(), number(), number());
        assert!(fields.next().is_none());
        let mut scratch = vec![T::NAN; len];
        let result = kendall_tau_b_merge(&x, &y, &mut scratch);
        if error == "-" {
            successes += 1;
            let actual = result.unwrap_or(T::NAN).to_f64();
            assert!(
                (actual - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
                "{row}: {actual}"
            );
            assert!(coarse.is_finite(), "{row}");
            assert!((coarse - oracle).abs() <= 1e-6 * scale, "{row}");
            external += 1;
        } else {
            errors += 1;
            let actual = match result {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".to_owned(),
                _ => "unexpected result".to_owned(),
            };
            assert_eq!(actual, error, "{row}");
        }
    }
    assert_eq!((successes, errors, external), (14, 10, 14));
}

#[test]
fn oracle_and_errors_f64() {
    replay::<f64>(include_str!("data/kendall_merge.tsv"));
}
#[test]
fn oracle_and_errors_f32() {
    replay::<f32>(include_str!("data/kendall_merge_f32.tsv"));
}

#[test]
fn count_limit_and_validation_order() {
    let x = vec![1.0_f32; 5794];
    assert!(matches!(
        kendall_tau_b_merge(&x, &x, &mut []),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        kendall_tau_b_merge(&[1.0, 2.0], &[f64::NAN, 1.0], &mut []),
        Err(Error::InvalidInput { name: "y", .. })
    ));
    assert!(matches!(
        kendall_tau_b_merge(&[1.0, 1.0], &[1.0, 2.0], &mut []),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
}
