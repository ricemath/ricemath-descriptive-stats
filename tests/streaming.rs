//! Running statistics: replay of exact-fraction check values and properties of the batch functions.
use ricemath_descriptive_stats::streaming::{
    ExponentialMoments, RunningCovariance, RunningMoments, RunningWeighted,
};
use ricemath_descriptive_stats::{
    Bias, Error, Float, kurtosis, mean, skewness, variance, weighted_variance,
};

fn list<T: Float>(text: &str) -> Vec<T> {
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap_or(f64::NAN)))
        .collect()
}

fn f(text: &str) -> f64 {
    text.parse().unwrap_or(f64::NAN)
}

/// `|a - b| <= tol * max(|b|, floor)`; a floor of 1 is for ratios that can be near zero.
fn close(a: f64, b: f64, tol: f64, floor: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(floor)
}

fn rows(path: &str, kind: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(path).expect("data file");
    text.lines()
        .filter(|l| l.starts_with(kind))
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect()
}

/// The oracle ratios from the exact sums (the one rounding of a division is far below the tolerances).
fn ratios(n: f64, m2: f64, m3: f64, m4: f64) -> (f64, f64) {
    let (a, b, c) = (m2 / n, m3 / n, m4 / n);
    (b / (a * a.sqrt()), c / a / a - 3.0)
}

fn check_state(m: &RunningMoments<f64>, row: &[String], tol: f64, tol_ratio: f64, tag: &str) {
    let (n, mean_o, m2, m3, m4) = (f(&row[3]), f(&row[4]), f(&row[5]), f(&row[6]), f(&row[7]));
    assert_eq!(f64::from(u32::try_from(m.count()).unwrap()), n, "{tag}");
    assert!(close(m.mean().unwrap(), mean_o, tol, 0.0), "{tag} mean");
    assert!(
        close(m.variance_population().unwrap(), m2 / n, tol, 0.0),
        "{tag} variance_population {} {}",
        m.variance_population().unwrap(),
        m2 / n
    );
    if n >= 2.0 {
        assert!(
            close(m.variance().unwrap(), m2 / (n - 1.0), tol, 0.0),
            "{tag} variance"
        );
    }
    if m2 > 0.0 {
        let (g1, g2) = ratios(n, m2, m3, m4);
        let (s, k) = (
            m.skewness(Bias::Biased).unwrap(),
            m.kurtosis(Bias::Biased).unwrap(),
        );
        assert!(close(s, g1, tol_ratio, 1.0), "{tag} skewness {s} {g1}");
        assert!(close(k, g2, tol_ratio, 1.0), "{tag} kurtosis {k} {g2}");
    }
    assert_eq!(m.min().unwrap(), f(&row[8]), "{tag} min");
    assert_eq!(m.max().unwrap(), f(&row[9]), "{tag} max");
}

fn offset(xs: &[f64]) -> bool {
    xs.first().is_some_and(|x| x.abs() > 1e8)
}

#[test]
fn push_one_by_one_matches_oracle_and_batch() {
    let all = rows("tests/data/streaming.tsv", "moments");
    assert_eq!(all.len(), 60);
    for row in &all {
        let xs = list::<f64>(&row[2]);
        let big = offset(&xs);
        let (tol, tol_ratio) = (1e-12, if big { 1e-9 } else { 1e-12 });
        let mut m = RunningMoments::<f64>::new();
        for &x in &xs {
            m.push(x).unwrap();
        }
        check_state(&m, row, tol, tol_ratio, &row[1]);
        // The batch functions of the crate agree too.
        assert!(
            close(m.mean().unwrap(), mean(&xs).unwrap(), tol, 0.0),
            "batch mean {}",
            row[1]
        );
        if xs.len() >= 2 {
            let b = variance(&xs, Bias::Corrected).unwrap();
            assert!(
                close(m.variance().unwrap(), b, tol, 0.0),
                "batch variance {}",
                row[1]
            );
        }
        // The batch ratios have their own error of about 1e-6 on the offset sets (the oracle
        // check above is the strict one), so the batch comparison is loose there.
        let tol_ratio = if big { 1e-5 } else { 1e-12 };
        for bias in [Bias::Biased, Bias::Corrected] {
            let (s, k) = (skewness(&xs, bias), kurtosis(&xs, bias));
            match (m.skewness(bias), s) {
                (Ok(a), Ok(b)) => assert!(close(a, b, tol_ratio, 1.0), "skew {} {a} {b}", row[1]),
                (a, b) => assert_eq!(a, b, "skew {}", row[1]),
            }
            match (m.kurtosis(bias), k) {
                (Ok(a), Ok(b)) => assert!(close(a, b, tol_ratio, 1.0), "kurt {} {a} {b}", row[1]),
                (a, b) => assert_eq!(a, b, "kurt {}", row[1]),
            }
        }
    }
}

#[test]
fn merge_of_parts_equals_one_pass_in_both_orders() {
    for row in &rows("tests/data/streaming.tsv", "moments") {
        let xs = list::<f64>(&row[2]);
        let big = offset(&xs);
        let tol_ratio = if big { 1e-9 } else { 1e-13 };
        for s in row[10].split(',').map(|v| v.parse::<usize>().unwrap()) {
            let (left, right) = xs.split_at(s);
            let (mut a, mut b) = (RunningMoments::<f64>::new(), RunningMoments::<f64>::new());
            a.push_slice(left).unwrap();
            b.push_slice(right).unwrap();
            let (mut ab, mut ba) = (a, b);
            ab.merge(&b).unwrap();
            ba.merge(&a).unwrap();
            for (m, tag) in [(ab, "ab"), (ba, "ba")] {
                check_state(&m, row, 1e-13, tol_ratio, &format!("{} {tag} {s}", row[1]));
            }
        }
    }
}

#[test]
fn empty_state_is_the_identity_of_merge() {
    let mut a = RunningMoments::<f64>::new();
    a.push_slice(&[1.0, 2.0, 7.0]).unwrap();
    let before = a;
    a.merge(&RunningMoments::new()).unwrap();
    assert_eq!(a, before);
    let mut e = RunningMoments::<f64>::new();
    e.merge(&before).unwrap();
    assert_eq!(e, before);
    e.reset();
    assert_eq!(e, RunningMoments::new());
}

#[test]
fn counts_under_the_minimum_give_the_batch_result() {
    let data = [1.0_f64, 2.0, 4.0, 8.0];
    for len in 0..=4 {
        let xs = &data[..len];
        let mut m = RunningMoments::<f64>::new();
        m.push_slice(xs).unwrap();
        assert_eq!(m.mean(), mean(xs), "mean {len}");
        for (a, b) in [
            (m.variance(), variance(xs, Bias::Corrected)),
            (m.variance_population(), variance(xs, Bias::Biased)),
        ] {
            match (a, b) {
                (Ok(a), Ok(b)) => assert!(close(a, b, 1e-13, 0.0), "variance {len}"),
                (a, b) => assert_eq!(a, b, "variance {len}"),
            }
        }
        for bias in [Bias::Biased, Bias::Corrected] {
            let (s, k) = (skewness(xs, bias), kurtosis(xs, bias));
            match (m.skewness(bias), s) {
                (Ok(a), Ok(b)) => assert!(close(a, b, 1e-13, 1.0), "skew {len}"),
                (a, b) => assert_eq!(a, b, "skew {len}"),
            }
            match (m.kurtosis(bias), k) {
                (Ok(a), Ok(b)) => assert!(close(a, b, 1e-13, 1.0), "kurt {len}"),
                (a, b) => assert_eq!(a, b, "kurt {len}"),
            }
        }
    }
    let mut c = RunningMoments::<f64>::new();
    c.push_slice(&[5.0, 5.0, 5.0, 5.0]).unwrap();
    assert_eq!(c.variance(), Ok(0.0));
    assert_eq!(c.skewness(Bias::Biased), skewness(&[5.0; 4], Bias::Biased));
    assert_eq!(c.kurtosis(Bias::Biased), kurtosis(&[5.0; 4], Bias::Biased));
}

#[test]
fn f32_forms_agree_within_1e_4() {
    let all = rows("tests/data/streaming_f32.tsv", "moments");
    assert_eq!(all.len(), 6);
    for row in &all {
        let xs = list::<f32>(&row[2]);
        assert_eq!(xs.len(), 1000);
        let mut m = RunningMoments::<f32>::new();
        m.push_slice(&xs).unwrap();
        let (n, m2, m3, m4) = (f(&row[3]), f(&row[5]), f(&row[6]), f(&row[7]));
        let (g1, g2) = ratios(n, m2, m3, m4);
        assert!(
            close(f64::from(m.mean().unwrap()), f(&row[4]), 1e-4, 1.0),
            "mean {}",
            row[1]
        );
        assert!(
            close(f64::from(m.variance().unwrap()), m2 / (n - 1.0), 1e-4, 0.0),
            "var"
        );
        assert!(
            close(f64::from(m.skewness(Bias::Biased).unwrap()), g1, 1e-4, 1.0),
            "skew"
        );
        assert!(
            close(f64::from(m.kurtosis(Bias::Biased).unwrap()), g2, 1e-4, 1.0),
            "kurt"
        );
        let (mut a, mut b) = (RunningMoments::<f32>::new(), RunningMoments::<f32>::new());
        a.push_slice(&xs[..400]).unwrap();
        b.push_slice(&xs[400..]).unwrap();
        a.merge(&b).unwrap();
        assert!(
            close(f64::from(a.variance().unwrap()), m2 / (n - 1.0), 1e-4, 0.0),
            "merge"
        );
    }
}

#[test]
fn state_is_at_most_64_bytes() {
    assert!(size_of::<RunningMoments<f64>>() <= 64);
}

#[test]
fn weighted_matches_oracle_batch_and_merge() {
    for row in &rows("tests/data/streaming.tsv", "weighted") {
        let (xs, ws) = (list::<f64>(&row[2]), list::<f64>(&row[3]));
        let (sw, mean_o, m2) = (f(&row[4]), f(&row[5]), f(&row[6]));
        let mut r = RunningWeighted::<f64>::new();
        for (&x, &w) in xs.iter().zip(&ws) {
            r.push(x, w).unwrap();
        }
        assert!(close(r.sum_of_weights(), sw, 1e-13, 0.0));
        assert!(
            close(r.mean().unwrap(), mean_o, 1e-13, 0.0),
            "mean {}",
            row[1]
        );
        assert!(
            close(r.variance().unwrap(), m2 / sw, 1e-12, 0.0),
            "variance {}",
            row[1]
        );
        let batch = weighted_variance(&xs, &ws).unwrap();
        assert!(
            close(r.variance().unwrap(), batch, 1e-12, 0.0),
            "batch {}",
            row[1]
        );
        let k = xs.len() / 2;
        let (mut a, mut b) = (RunningWeighted::<f64>::new(), RunningWeighted::<f64>::new());
        for i in 0..xs.len() {
            let part = if i < k { &mut a } else { &mut b };
            part.push(xs[i], ws[i]).unwrap();
        }
        let mut ba = b;
        a.merge(&b).unwrap();
        ba.merge(&RunningWeighted::new()).unwrap();
        assert!(
            close(a.variance().unwrap(), m2 / sw, 1e-12, 0.0),
            "merge {}",
            row[1]
        );
        assert!(
            close(a.mean().unwrap(), mean_o, 1e-13, 0.0),
            "merge mean {}",
            row[1]
        );
    }
}

#[test]
fn covariance_matches_oracle_and_merge() {
    for row in &rows("tests/data/streaming.tsv", "cov") {
        let (xs, ys) = (list::<f64>(&row[2]), list::<f64>(&row[3]));
        let (mx, my, sxx, syy, sxy) = (f(&row[4]), f(&row[5]), f(&row[6]), f(&row[7]), f(&row[8]));
        let n = f64::from(u32::try_from(xs.len()).unwrap());
        let k = xs.len() / 2;
        let (mut whole, mut a, mut b) = (
            RunningCovariance::<f64>::new(),
            RunningCovariance::new(),
            RunningCovariance::new(),
        );
        for i in 0..xs.len() {
            whole.push(xs[i], ys[i]).unwrap();
            if i < k {
                a.push(xs[i], ys[i])
            } else {
                b.push(xs[i], ys[i])
            }
            .unwrap();
        }
        let mut joined = a;
        joined.merge(&b).unwrap();
        for (c, tag) in [(whole, "whole"), (joined, "merge")] {
            assert!(
                close(c.covariance().unwrap(), sxy / (n - 1.0), 1e-12, 0.0),
                "{tag} cov {}",
                row[1]
            );
            assert!(
                close(
                    c.correlation().unwrap(),
                    sxy / (sxx.sqrt() * syy.sqrt()),
                    1e-12,
                    0.0
                ),
                "{tag} corr"
            );
            assert!(
                close(c.slope().unwrap(), sxy / sxx, 1e-12, 0.0),
                "{tag} slope"
            );
            assert!(
                close(c.intercept().unwrap(), my - sxy / sxx * mx, 1e-10, 1.0),
                "{tag} intercept"
            );
        }
    }
}

#[test]
fn exponential_matches_direct_weighted_sums() {
    for row in &rows("tests/data/streaming.tsv", "ewm") {
        let (alpha, xs) = (f(&row[2]), list::<f64>(&row[3]));
        let mut e = ExponentialMoments::<f64>::new(alpha).unwrap();
        for &x in &xs {
            e.push(x).unwrap();
        }
        assert!(
            close(e.mean().unwrap(), f(&row[4]), 1e-13, 1.0),
            "mean {}",
            row[1]
        );
        let v = f(&row[5]);
        assert!(
            (e.variance().unwrap() - v).abs() <= 1e-12 * v.max(1e-3),
            "variance {}",
            row[1]
        );
    }
}

#[test]
fn invalid_inputs_give_errors() {
    let mut m = RunningMoments::<f64>::new();
    m.push(1.0).unwrap();
    for bad in [f64::NAN, f64::INFINITY] {
        assert!(matches!(
            m.push(bad),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(matches!(
            m.push_slice(&[2.0, bad]),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    assert_eq!(m.count(), 1, "a failed push leaves the state");
    let mut w = RunningWeighted::<f64>::new();
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            w.push(1.0, bad),
            Err(Error::InvalidInput { name: "w", .. })
        ));
    }
    assert!(matches!(
        w.push(f64::NAN, 1.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    let mut c = RunningCovariance::<f64>::new();
    assert!(matches!(
        c.push(1.0, f64::NAN),
        Err(Error::InvalidInput { name: "y", .. })
    ));
    assert!(matches!(
        c.push(f64::NAN, 1.0),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    c.push(1.0, 2.0).unwrap();
    c.push(1.0, 3.0).unwrap();
    assert!(matches!(c.slope(), Err(Error::NoValue { .. })));
    assert!(matches!(c.correlation(), Err(Error::NoValue { .. })));
}

#[test]
fn invalid_exponential_inputs_give_errors() {
    for bad in [0.0, -0.5, 1.5, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            ExponentialMoments::<f64>::new(bad),
            Err(Error::InvalidInput { name: "alpha", .. })
        ));
    }
    assert!(ExponentialMoments::<f64>::new(1.0).is_ok());
    let mut e = ExponentialMoments::<f64>::new(0.5).unwrap();
    assert!(matches!(e.mean(), Err(Error::InvalidInput { .. })));
    assert!(matches!(
        e.push(f64::NAN),
        Err(Error::InvalidInput { name: "x", .. })
    ));
}

#[test]
fn f32_count_limit_is_an_error() {
    let mut a = RunningMoments::<f32>::new();
    a.push(1.0).unwrap();
    for _ in 0..23 {
        let copy = a;
        a.merge(&copy).unwrap();
    }
    assert_eq!(a.count(), 1 << 23);
    let copy = a;
    assert!(matches!(
        a.merge(&copy),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert_eq!(a.count(), 1 << 23);
}
