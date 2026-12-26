//! Given the oracle rows of `tests/data/ratio.tsv`, when the ratio of means runs for f64 and f32, then the kind is equal and the limits agree within the stated tolerance.
use ricemath_descriptive_stats::{
    Bias, Error, RatioKind, Variances, mean, ratio_of_means, ratio_of_means_from_summary,
    ratio_of_means_paired, t_test_paired, variance,
};

type Res = Result<(), Box<dyn core::error::Error>>;

fn var_of(s: &str) -> Variances {
    if s == "welch" {
        Variances::Welch
    } else {
        Variances::Pooled
    }
}

fn parts(
    kind: &str,
    lo: &str,
    hi: &str,
) -> Result<(String, f64, f64), Box<dyn core::error::Error>> {
    if kind == "unlimited" {
        return Ok((kind.into(), 0.0, 0.0));
    }
    Ok((kind.into(), lo.parse()?, hi.parse()?))
}

fn same_kind(kind: &str, got: &RatioKind<f64>) -> bool {
    matches!(
        (kind, got),
        ("bounded", RatioKind::Bounded { .. })
            | ("outside", RatioKind::Outside { .. })
            | ("unlimited", RatioKind::Unlimited)
    )
}

fn ends(k: &RatioKind<f64>) -> (f64, f64) {
    match *k {
        RatioKind::Bounded { lower, upper } => (lower, upper),
        RatioKind::Outside { up_to, from } => (up_to, from),
        _ => (0.0, 0.0),
    }
}

fn check(got: &RatioKind<f64>, ratio: f64, want: &(String, f64, f64), tol: f64, line: &str) {
    assert!(
        same_kind(&want.0, got),
        "kind: got {got:?}, want {}: {line}",
        want.0
    );
    let (a, b) = ends(got);
    let scale = want.1.abs().max(want.2.abs()).max(ratio.abs());
    assert!(
        (a - want.1).abs() <= tol * scale,
        "first limit: got {a}, want {}: {line}",
        want.1
    );
    assert!(
        (b - want.2).abs() <= tol * scale,
        "second limit: got {b}, want {}: {line}",
        want.2
    );
}

fn run<T>(f: &[&str], single: bool) -> Result<(RatioKind<f64>, f64), Error>
where
    T: ricemath_descriptive_stats::Float + core::str::FromStr + Into<f64>,
    T::Err: core::fmt::Debug,
{
    let conf: T = f[4]
        .parse()
        .map_err(|_| Error::NoValue { reason: "parse" })?;
    let v = var_of(f[3]);
    let res = if f[0] == "ratio_of_means_from_summary" {
        let a: Vec<&str> = f[1].split(',').collect();
        let b: Vec<&str> = f[2].split(',').collect();
        let p = |s: &str| {
            s.parse::<T>()
                .map_err(|_| Error::NoValue { reason: "parse" })
        };
        let n = |s: &str| {
            s.parse::<usize>()
                .map_err(|_| Error::NoValue { reason: "parse" })
        };
        ratio_of_means_from_summary(
            p(a[0])?,
            p(a[1])?,
            n(a[2])?,
            p(b[0])?,
            p(b[1])?,
            n(b[2])?,
            v,
            conf,
        )?
    } else {
        let x: Vec<T> = f[1]
            .split(',')
            .map(|s| s.parse().map_err(|_| Error::NoValue { reason: "parse" }))
            .collect::<Result<_, _>>()?;
        let y: Vec<T> = f[2]
            .split(',')
            .map(|s| s.parse().map_err(|_| Error::NoValue { reason: "parse" }))
            .collect::<Result<_, _>>()?;
        if single {
            ratio_of_means_paired(&x, &y, conf)?
        } else {
            ratio_of_means(&x, &y, v, conf)?
        }
    };
    let k = match res.kind {
        RatioKind::Bounded { lower, upper } => RatioKind::Bounded {
            lower: lower.into(),
            upper: upper.into(),
        },
        RatioKind::Outside { up_to, from } => RatioKind::Outside {
            up_to: up_to.into(),
            from: from.into(),
        },
        RatioKind::AtMost(v) => RatioKind::AtMost(v.into()),
        RatioKind::AtLeast(v) => RatioKind::AtLeast(v.into()),
        _ => RatioKind::Unlimited,
    };
    Ok((k, res.ratio.into()))
}

fn rows() -> Result<Vec<String>, std::io::Error> {
    let text = std::fs::read_to_string("tests/data/ratio.tsv")?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(String::from)
        .collect())
}

#[test]
fn oracle_rows_f64_and_f32() -> Res {
    let mut kinds = [0_usize; 3];
    for line in rows()? {
        let f: Vec<&str> = line.split('\t').collect();
        let want = parts(f[5], f[9], f[10])?;
        let paired = f[0] == "ratio_of_means_paired";
        let (k, ratio) = run::<f64>(&f[..5], paired)?;
        check(&k, ratio, &want, 1e-9, &line);
        let want_ratio: f64 = f[6].parse()?;
        assert!(
            (ratio - want_ratio).abs() <= 1e-12 * want_ratio.abs(),
            "ratio: {line}"
        );
        kinds[usize::from(f[5] == "outside") + 2 * usize::from(f[5] == "unlimited")] += 1;
        let big = f[1]
            .split(',')
            .chain(f[2].split(','))
            .filter_map(|s| s.parse::<f64>().ok())
            .any(|v| v.abs() > 1e15);
        if !big {
            let (k, ratio) = run::<f32>(&f[..5], paired)?;
            check(&k, ratio, &want, 2e-3, &line);
        }
    }
    assert!(
        kinds.iter().all(|&c| c > 10),
        "every kind has rows: {kinds:?}"
    );
    Ok(())
}

fn data() -> (Vec<f64>, Vec<f64>) {
    let x: Vec<f64> = (0..12)
        .map(|i| 9.0 + f64::from((i * 7) % 11) / 5.0)
        .collect();
    let y: Vec<f64> = x
        .iter()
        .zip(0_u32..)
        .map(|(a, i)| a / 2.0 + (f64::from((i * 5) % 7) - 3.0) / 9.0)
        .collect();
    (x, y)
}

#[test]
fn y_not_refused_means_not_bounded() {
    // Paired data: the t test of `mean(y) = 0` is the one-sample test of y, with the same df.
    let (x, _) = data();
    for (shift, conf) in [
        (0.0, 0.95),
        (0.4, 0.95),
        (3.0, 0.9),
        (6.0, 0.99),
        (0.05, 0.5),
    ] {
        let y: Vec<f64> = (0..12)
            .map(|i| shift + f64::from((i * 5) % 7) / 4.0 - 1.0)
            .collect();
        let zero = vec![0.0; 12];
        let t = t_test_paired(&y, &zero, conf);
        let (Ok(t), Ok(r)) = (t, ratio_of_means_paired(&x, &y, conf)) else {
            continue;
        };
        let refused = t.p_two_sided <= 1.0 - conf;
        assert_eq!(
            matches!(r.kind, RatioKind::Bounded { .. }),
            refused,
            "shift {shift}"
        );
    }
}

#[test]
fn paired_test_accepts_inside_and_refuses_outside() -> Res {
    let (x, y) = data();
    let conf = 0.95;
    let r = ratio_of_means_paired(&x, &y, conf)?;
    let RatioKind::Bounded { lower, upper } = r.kind else {
        return Err("not bounded".into());
    };
    assert!(lower < r.ratio && r.ratio < upper);
    let width = upper - lower;
    let test = |q: f64| -> Result<bool, Error> {
        let scaled: Vec<f64> = y.iter().map(|b| q * b).collect();
        Ok(t_test_paired(&x, &scaled, conf)?.p_two_sided > 1.0 - conf)
    };
    for q in [
        r.ratio,
        lower + width / 20.0,
        upper - width / 20.0,
        lower + width * 1e-6,
    ] {
        assert!(test(q)?, "inside {q}");
        assert!(contains(&r.kind, q));
    }
    for q in [
        lower - width / 20.0,
        upper + width / 20.0,
        lower - width,
        upper + width,
    ] {
        assert!(!test(q)?, "outside {q}");
        assert!(!contains(&r.kind, q));
    }
    Ok(())
}

#[test]
fn raw_and_summary_agree() -> Res {
    let (x, y) = data();
    let xs: Vec<f64> = x.iter().map(|a| a * 1.3).collect();
    for v in [Variances::Pooled, Variances::Welch] {
        for (a, b) in [(&x, &y), (&xs, &y), (&y, &x)] {
            let raw = ratio_of_means(a, b, v, 0.95)?;
            let s = |d: &Vec<f64>| -> Result<(f64, f64, usize), Error> {
                Ok((mean(d)?, variance(d, Bias::Corrected)?.sqrt(), d.len()))
            };
            let ((m1, s1, n1), (m2, s2, n2)) = (s(a)?, s(b)?);
            let sum = ratio_of_means_from_summary(m1, s1, n1, m2, s2, n2, v, 0.95)?;
            assert!(same_kind_of(&raw.kind, &sum.kind));
            let (p, q) = (ends(&raw.kind), ends(&sum.kind));
            let scale = raw.ratio.abs().max(p.0.abs()).max(p.1.abs());
            assert!((p.0 - q.0).abs() <= 1e-10 * scale && (p.1 - q.1).abs() <= 1e-10 * scale);
            assert!((raw.df - sum.df).abs() <= 1e-10 * raw.df);
        }
    }
    Ok(())
}

fn same_kind_of(a: &RatioKind<f64>, b: &RatioKind<f64>) -> bool {
    core::mem::discriminant(a) == core::mem::discriminant(b)
}

#[test]
fn invalid_inputs() {
    let ok = [1.0_f64, 2.0, 3.0];
    assert!(matches!(
        ratio_of_means(&ok, &ok, Variances::Pooled, 1.0),
        Err(Error::InvalidInput {
            name: "confidence",
            ..
        })
    ));
    assert!(matches!(
        ratio_of_means(&[1.0], &ok, Variances::Pooled, 0.9),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    assert!(matches!(
        ratio_of_means(&ok, &[1.0, f64::NAN], Variances::Welch, 0.9),
        Err(Error::InvalidInput { name: "y", .. })
    ));
    assert!(matches!(
        ratio_of_means_paired(&ok, &[1.0, 2.0], 0.9),
        Err(Error::InvalidInput { name: "y", .. })
    ));
    assert!(matches!(
        ratio_of_means_from_summary(1.0, -1.0, 4, 1.0, 1.0, 4, Variances::Pooled, 0.9),
        Err(Error::InvalidInput { name: "sd1", .. })
    ));
    assert!(matches!(
        ratio_of_means_from_summary(1.0, 1.0, 1, 1.0, 1.0, 4, Variances::Pooled, 0.9),
        Err(Error::InvalidInput { name: "n1", .. })
    ));
}

#[test]
fn degenerate_cases() -> Res {
    let ok = [1.0_f64, 2.0, 3.0];
    // Both variances 0: the limits equal the ratio; the mean below the line 0 is an error.
    let r = ratio_of_means(&[6.0_f64, 6.0, 6.0], &[2.0, 2.0], Variances::Welch, 0.95)?;
    assert_eq!(
        r.kind,
        RatioKind::Bounded {
            lower: r.ratio,
            upper: r.ratio
        }
    );
    assert!((r.ratio - 3.0).abs() < 1e-15);
    assert!(matches!(
        ratio_of_means(&[6.0, 6.0], &[0.0, 0.0], Variances::Pooled, 0.95),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        ratio_of_means_from_summary(1.0, 0.0, 4, 0.0, 0.0, 4, Variances::Welch, 0.95),
        Err(Error::NoValue { .. })
    ));
    // The mean of y is 0 with spread: the ratio is not defined.
    assert!(matches!(
        ratio_of_means(&ok, &[-1.0, 1.0], Variances::Pooled, 0.95),
        Err(Error::NoValue { .. })
    ));
    // Welch df is not a whole number for unequal spread.
    let w = ratio_of_means_from_summary(10.0_f64, 3.0, 6, 5.0, 0.5, 9, Variances::Welch, 0.95)?;
    assert!((w.df - w.df.round()).abs() > 1e-6);
    Ok(())
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.unit().ln()).sqrt() * (core::f64::consts::TAU * self.unit()).cos()
    }
}

#[test]
fn seeded_coverage_for_normal_data() {
    // Equal-variance normal data: the set must hold the true ratio in about 95 per cent of runs,
    // also when the mean of y is small and the set is not an interval.
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    for (my, n, expect_open) in [(6.0, 10_usize, false), (1.2, 8, true)] {
        let (mut hit, mut open, runs) = (0_u32, 0_u32, 1500_u32);
        for _ in 0..runs {
            let x: Vec<f64> = (0..n).map(|_| 2.0 * my + rng.normal()).collect();
            let y: Vec<f64> = (0..n).map(|_| my + rng.normal()).collect();
            let Ok(r) = ratio_of_means(&x, &y, Variances::Pooled, 0.95) else {
                continue;
            };
            hit += u32::from(contains(&r.kind, 2.0));
            open += u32::from(!matches!(r.kind, RatioKind::Bounded { .. }));
        }
        let cover = f64::from(hit) / f64::from(runs);
        assert!(
            (0.93..=0.97).contains(&cover),
            "coverage {cover} for mean {my}"
        );
        assert_eq!(open > 0, expect_open, "unbounded sets: {open}");
    }
}

/// Whether `r` is in the set of the limits (the public type has no such method).
fn contains(kind: &RatioKind<f64>, r: f64) -> bool {
    match *kind {
        RatioKind::Bounded { lower, upper } => r >= lower && r <= upper,
        RatioKind::Outside { up_to, from } => r <= up_to || r >= from,
        RatioKind::AtMost(v) => r <= v,
        RatioKind::AtLeast(v) => r >= v,
        RatioKind::Unlimited => true,
        _ => false,
    }
}
