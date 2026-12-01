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

#[test]
fn exact_distribution_matches_sign_enumeration() {
    let samples: Vec<_> = (0_u32..64)
        .map(|mask| {
            core::array::from_fn::<_, 6, _>(|i| {
                let magnitude = f64::from(u32::try_from(i + 1).unwrap_or(0));
                if mask & (1 << i) == 0 {
                    -magnitude
                } else {
                    magnitude
                }
            })
        })
        .collect();
    let sums: Vec<_> = samples
        .iter()
        .map(|data| data.iter().filter(|&&v| v > 0.0).sum::<f64>())
        .collect();
    for (data, &statistic) in samples.iter().zip(&sums) {
        let less =
            f64::from(u32::try_from(sums.iter().filter(|&&s| s <= statistic).count()).unwrap_or(0))
                / 64.0;
        let greater =
            f64::from(u32::try_from(sums.iter().filter(|&&s| s >= statistic).count()).unwrap_or(0))
                / 64.0;
        for (alternative, expected) in [
            (Alternative::Less, less),
            (Alternative::Greater, greater),
            (Alternative::TwoSided, (2.0 * less.min(greater)).min(1.0)),
        ] {
            close(
                run(data, ZeroMethod::Wilcox, alternative, Method::Exact, false).p_value,
                expected,
            );
        }
    }
}

#[test]
fn scratch_checks_precede_method_checks_and_preserve_suffix() {
    let mut short = [0.0_f64; 3];
    assert!(matches!(
        wilcoxon(
            &[1.0, 1.0, 3.0],
            ZeroMethod::Wilcox,
            Alternative::Less,
            Method::Exact,
            false,
            &mut short
        ),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    let mut room = [99.0; 5];
    assert!(
        wilcoxon(
            &[1.0, 2.0, 3.0],
            ZeroMethod::Wilcox,
            Alternative::Less,
            Method::Exact,
            false,
            &mut room
        )
        .is_ok()
    );
    close(room.get(4).copied().unwrap_or(f64::NAN), 99.0);
}
