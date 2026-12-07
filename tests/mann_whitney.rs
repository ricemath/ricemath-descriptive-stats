//! Replay and property tests for the Mann-Whitney U test.
mod common;
use common::Out;
use ricemath_descriptive_stats::mann_whitney::mann_whitney;
use ricemath_descriptive_stats::{Alternative, Error, Float, Method, TestResult};

#[test]
fn replay_f64() {
    let counts = common::replay::<f64, _>("mann_whitney", |x, y, a| {
        mann_whitney(
            x,
            y,
            common::alternative(a[0]),
            common::method(a[1]),
            common::flag(a[2]),
            &mut vec![f64::ZERO; x.len() + y.len() + x.len() * y.len() / 2 + 1],
        )
        .map(Out::from)
    });
    assert_eq!(counts, (122, 26));
}

#[test]
fn replay_f32() {
    let counts = common::replay::<f32, _>("mann_whitney", |x, y, a| {
        mann_whitney(
            x,
            y,
            common::alternative(a[0]),
            common::method(a[1]),
            common::flag(a[2]),
            &mut vec![f32::ZERO; x.len() + y.len() + x.len() * y.len() / 2 + 1],
        )
        .map(Out::from)
    });
    assert_eq!(counts, (116, 32));
}

fn evaluate(
    x: &[f64],
    y: &[f64],
    alternative: Alternative,
    method: Method,
    continuity: bool,
) -> TestResult<f64> {
    let result = mann_whitney(
        x,
        y,
        alternative,
        method,
        continuity,
        &mut vec![0.0; (x.len() + y.len()).max(x.len() * y.len() / 2 + 1)],
    );
    assert!(result.is_ok(), "{result:?}");
    result.unwrap_or(TestResult {
        statistic: f64::NAN,
        p_value: f64::NAN,
    })
}

#[test]
fn symmetry_and_shift() {
    let x = [1.5, 3.0, 4.25, 8.0];
    let y = [2.0, 5.5, 6.0];
    let shifted_x = x.map(|v| v + 100.0);
    let shifted_y = y.map(|v| v + 100.0);
    for method in [Method::Exact, Method::Asymptotic] {
        for continuity in [false, true] {
            for alternative in [
                Alternative::Less,
                Alternative::Greater,
                Alternative::TwoSided,
            ] {
                let r = evaluate(&x, &y, alternative, method, continuity);
                let shifted = evaluate(&shifted_x, &shifted_y, alternative, method, continuity);
                assert_eq!(r, shifted);
            }
            let less = evaluate(&x, &y, Alternative::Less, method, continuity);
            let greater = evaluate(&y, &x, Alternative::Greater, method, continuity);
            assert_eq!(less.statistic + greater.statistic, 12.0);
            assert!((less.p_value - greater.p_value).abs() <= 1e-14 * less.p_value);
        }
    }
}

#[test]
fn exact_distribution_is_a_probability() {
    let singleton = evaluate(&[1.0], &[2.0, 3.0], Alternative::Less, Method::Exact, false);
    assert_eq!(singleton.p_value, 1.0 / 3.0);
    // Enumerate all 3-of-7 rank assignments, independently counting the null mass.
    let mut frequencies = [0_u32; 13];
    let mut cdf = [0.0; 13];
    for a in 1_u32..=5 {
        for b in a + 1..=6 {
            for c in b + 1..=7 {
                let x = [f64::from(a), f64::from(b), f64::from(c)];
                let y: Vec<f64> = (1_u32..=7)
                    .filter(|v| ![a, b, c].contains(v))
                    .map(f64::from)
                    .collect();
                let r = evaluate(&x, &y, Alternative::Less, Method::Exact, false);
                let u = usize::try_from(a + b + c - 6).unwrap_or(usize::MAX);
                assert_eq!(r.statistic, f64::from(a + b + c - 6));
                if let (Some(f), Some(p)) = (frequencies.get_mut(u), cdf.get_mut(u)) {
                    *f += 1;
                    *p = r.p_value;
                }
            }
        }
    }
    let mut total = 0;
    let mut previous = 0.0;
    for (frequency, p) in frequencies.into_iter().zip(cdf) {
        total += frequency;
        assert!(p >= previous);
        assert!((p - previous - f64::from(frequency) / 35.0).abs() < 1e-15);
        previous = p;
    }
    assert_eq!(total, 35);
    assert_eq!(previous, 1.0);
}

#[test]
fn invalid_and_degenerate_inputs() {
    let run = |x: &[f64], y: &[f64], method| {
        mann_whitney(x, y, Alternative::Less, method, false, &mut [0.0; 16])
    };
    assert!(matches!(
        run(&[1.0, 2.0], &[2.0, 3.0], Method::Exact),
        Err(Error::InvalidInput { name: "method", .. })
    ));
    assert!(matches!(
        run(&[], &[2.0], Method::Exact),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        run(&[1.0], &[1.0], Method::Asymptotic),
        Err(Error::NoValue { .. })
    ));
}
