//! Fixture replay and independent properties of the signed-rank test.

mod common;

use common::Out;
use ricemath_stats::wilcoxon::wilcoxon;
use ricemath_stats::{Alternative, Error, Float, Method, TestResult, ZeroMethod};

fn replay<T: Float>() {
    let counts = common::replay::<T, _>("wilcoxon", |x, _, a| {
        wilcoxon(
            x,
            common::zero(a[0]),
            common::alternative(a[1]),
            common::method(a[2]),
            common::flag(a[3]),
            &mut vec![T::ZERO; x.len() + x.len() * (x.len() + 1) / 4 + 1],
        )
        .map(Out::from)
    });
    assert_eq!(counts, (369, 69));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn run(
    data: &[f64],
    zero: ZeroMethod,
    alternative: Alternative,
    method: Method,
    continuity: bool,
) -> TestResult<f64> {
    let result = wilcoxon(
        data,
        zero,
        alternative,
        method,
        continuity,
        &mut vec![0.0; data.len() + data.len() * (data.len() + 1) / 4 + 1],
    );
    assert!(result.is_ok(), "{result:?}");
    result.unwrap_or(TestResult {
        statistic: f64::NAN,
        p_value: f64::NAN,
    })
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-14 * a.abs().max(b.abs()), "{a} != {b}");
}

#[test]
fn negation_and_scale() {
    let data = [0.5, -1.25, 2.0, 3.5, -0.75, 4.0];
    let negated = data.map(|v| -v);
    let scaled = data.map(|v| v * 7.0);
    for method in [Method::Exact, Method::Asymptotic] {
        for continuity in [false, true] {
            for zero in [ZeroMethod::Wilcox, ZeroMethod::Pratt, ZeroMethod::Zsplit] {
                for (a, opposite) in [
                    (Alternative::Less, Alternative::Greater),
                    (Alternative::Greater, Alternative::Less),
                    (Alternative::TwoSided, Alternative::TwoSided),
                ] {
                    let original = run(&data, zero, a, method, continuity);
                    let neg = run(&negated, zero, opposite, method, continuity);
                    let scale = run(&scaled, zero, a, method, continuity);
                    close(neg.statistic, 21.0 - original.statistic);
                    close(neg.p_value, original.p_value);
                    close(scale.statistic, original.statistic);
                    close(scale.p_value, original.p_value);
                }
            }
        }
    }
}

#[test]
fn exact_tail_and_symmetric_ties() {
    let r = run(
        &[1.0, 2.0, 3.0],
        ZeroMethod::Wilcox,
        Alternative::Greater,
        Method::Exact,
        false,
    );
    close(r.p_value, 1.0 / 8.0);
    let r = run(
        &[-3.0, -1.0, 1.0, 3.0],
        ZeroMethod::Wilcox,
        Alternative::TwoSided,
        Method::Asymptotic,
        false,
    );
    close(r.p_value, 1.0);
}

#[test]
fn input_errors() {
    let mut scratch = [0.0_f64; 32];
    assert!(matches!(
        wilcoxon(
            &[0.0, 0.0],
            ZeroMethod::Wilcox,
            Alternative::Less,
            Method::Exact,
            false,
            &mut scratch
        ),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        wilcoxon(
            &[0.0, 1.0],
            ZeroMethod::Pratt,
            Alternative::Less,
            Method::Exact,
            false,
            &mut scratch
        ),
        Err(Error::InvalidInput { name: "method", .. })
    ));
    assert!(matches!(
        wilcoxon(
            &[],
            ZeroMethod::Wilcox,
            Alternative::Less,
            Method::Exact,
            false,
            &mut scratch
        ),
        Err(Error::InvalidInput { name: "data", .. })
    ));
}
