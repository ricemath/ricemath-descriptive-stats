//! Tests of `censored`: product-limit estimate, log-rank test, generalized Kendall statistic.
//! Reference values come from `tools/oracle/gen_censored.py` (`tests/fixtures/censored.tsv`);
//! the identities below are checked against the crate's other functions. No value is typed by
//! hand except small inputs.

use ricemath_descriptive_stats::{
    Alternative, CensoredWeight, Censoring, Error, Method, generalized_kendall, kaplan_meier,
    kaplan_meier_at, kaplan_meier_interval, kaplan_meier_mean, kaplan_meier_quantile,
    kendall_tau_b, logrank_test, mann_whitney,
};

type Row = Vec<String>;

fn rows(kind: &str) -> Vec<Row> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/censored.tsv");
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|r| r.first().map(String::as_str) == Some(kind))
        .collect()
}

fn field(rs: &[Row], case: &str, name: &str) -> f64 {
    let r = rs.iter().find(|r| r[1] == case && r[5] == name).unwrap();
    r[6].parse().unwrap()
}

fn cases(rs: &[Row]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for r in rs {
        if !out.contains(&r[1]) {
            out.push(r[1].clone());
        }
    }
    out
}

fn data(s: &str) -> (Vec<f64>, Vec<bool>) {
    s.split(',')
        .map(|p| {
            let (v, f) = p.split_once(':').unwrap();
            (v.parse::<f64>().unwrap(), f == "1")
        })
        .unzip()
}

fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn cens(s: &str) -> Censoring {
    if s.starts_with("left") {
        Censoring::Left
    } else {
        Censoring::Right
    }
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
}

const TOL: f64 = 1e-13;

struct Km {
    steps: usize,
    values: Vec<f64>,
    cdf: Vec<f64>,
    var: Vec<f64>,
    below: f64,
    below_var: f64,
}

fn run_km(v: &[f64], d: &[bool], c: Censoring) -> Km {
    let n = v.len();
    let (mut o, mut ov, mut of, mut ova) = (vec![0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let r = kaplan_meier(v, d, c, &mut o, &mut ov, &mut of, &mut ova).unwrap();
    ov.truncate(r.steps);
    of.truncate(r.steps);
    ova.truncate(r.steps);
    Km {
        steps: r.steps,
        values: ov,
        cdf: of,
        var: ova,
        below: r.below_first,
        below_var: r.below_first_variance,
    }
}

#[test]
fn kaplan_meier_matches_the_reference_rows() {
    let rs = rows("km");
    for case in cases(&rs) {
        let r = rs.iter().find(|r| r[1] == case).unwrap();
        let (v, d) = data(&r[3]);
        let c = cens(&r[2]);
        let k = run_km(&v, &d, c);
        for j in 0..k.steps {
            close(k.values[j], field(&rs, &case, &format!("value[{j}]")), 0.0);
            close(k.cdf[j], field(&rs, &case, &format!("cdf[{j}]")), TOL);
            close(k.var[j], field(&rs, &case, &format!("var[{j}]")), TOL);
        }
        assert!(
            rs.iter()
                .all(|r| r[1] != case || r[5] != format!("value[{}]", k.steps))
        );
        close(k.below, field(&rs, &case, "below"), TOL);
        close(k.below_var, field(&rs, &case, "below_var"), TOL);
        let mut o = vec![0; v.len()];
        let m = kaplan_meier_mean(&v, &d, c, &mut o).unwrap();
        close(m.mean, field(&rs, &case, "mean"), TOL);
        close(m.variance, field(&rs, &case, "mean_var"), TOL);
        assert_eq!(
            m.restricted,
            field(&rs, &case, "restricted") > 0.5,
            "{case}"
        );
        if d.iter().all(|&f| f) {
            // No limits: a mean of the data, the variance of the mean sum (x - mean)^2 / n^2.
            close(m.mean, field(&rs, &case, "plain_mean"), TOL);
            close(m.variance, field(&rs, &case, "plain_var"), TOL);
            assert!(!m.restricted);
        }
    }
}

#[test]
fn kaplan_meier_at_and_quantile() {
    let (v, d) = data("1:1,2:1,2:0,3:1,4:0");
    let k = run_km(&v, &d, Censoring::Right);
    assert_eq!(
        kaplan_meier_at(0.5, &k.values, &k.cdf, k.below).unwrap(),
        0.0
    );
    assert_eq!(
        kaplan_meier_at(1.0, &k.values, &k.cdf, k.below).unwrap(),
        k.cdf[0]
    );
    assert_eq!(
        kaplan_meier_at(2.9, &k.values, &k.cdf, k.below).unwrap(),
        k.cdf[1]
    );
    assert_eq!(
        kaplan_meier_at(99.0, &k.values, &k.cdf, k.below).unwrap(),
        k.cdf[2]
    );
    assert_eq!(
        kaplan_meier_quantile(0.15, &k.values, &k.cdf, k.below).unwrap(),
        1.0
    );
    assert_eq!(
        kaplan_meier_quantile(0.5, &k.values, &k.cdf, k.below).unwrap(),
        3.0
    );
    // F stops at 0.7: the quantile lies among the lower limits.
    assert!(matches!(
        kaplan_meier_quantile(0.9, &k.values, &k.cdf, k.below),
        Err(Error::NoValue { .. })
    ));
    // Left: F below the first detected value is positive; a quantile at or below it is unknown.
    let (v, d) = data("1:0,2:1,2:0,3:1,4:1");
    let k = run_km(&v, &d, Censoring::Left);
    assert!(k.below > 0.0);
    assert!(matches!(
        kaplan_meier_quantile(k.below, &k.values, &k.cdf, k.below),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(
        kaplan_meier_at(k.values[0] - 1.0, &k.values, &k.cdf, k.below).unwrap(),
        k.below
    );
}

#[test]
fn no_limits_equals_the_empirical_distribution() {
    let v = [1.0_f64, 2.0, 2.0, 3.0, 4.0, 7.0];
    let k = run_km(&v, &[true; 6], Censoring::Right);
    let n = 6.0;
    for j in 0..k.steps {
        let f = num(v.iter().filter(|&&x| x <= k.values[j]).count()) / n;
        close(k.cdf[j], f, TOL);
        close(k.var[j], f * (1.0 - f) / n, TOL);
        let mut o = [0; 6];
        let q = kaplan_meier_quantile(f - 0.01, &k.values, &k.cdf, 0.0).unwrap();
        assert!(num(v.iter().filter(|&&x| x <= q).count()) / n >= f - 0.01);
        let _ = &mut o;
    }
}

#[test]
fn reflection_and_shift() {
    let (v, d) = data("3:1,5:1,5:0,6:1,8:1,8:1,9:0,12:0,12:1,2:0");
    let neg: Vec<f64> = v.iter().map(|x| -x).collect();
    let right = run_km(&v, &d, Censoring::Right);
    let left = run_km(&neg, &d, Censoring::Left);
    assert_eq!(right.steps, left.steps);
    // F of the Left data at -y is one minus P(X < y) of the Right data.
    for j in 0..right.steps {
        let jl = right.steps - 1 - j;
        close(left.values[jl], -right.values[j], 0.0);
        let before = if j == 0 {
            right.below
        } else {
            right.cdf[j - 1]
        };
        close(left.cdf[jl], 1.0 - before, TOL);
    }
    let (mut o1, mut o2) = (vec![0; 10], vec![0; 10]);
    let a = kaplan_meier_mean(&v, &d, Censoring::Right, &mut o1).unwrap();
    let b = kaplan_meier_mean(&neg, &d, Censoring::Left, &mut o2).unwrap();
    close(a.mean, -b.mean, TOL);
    close(a.variance, b.variance, TOL);
    assert_eq!(a.restricted, b.restricted);
    let shifted: Vec<f64> = v.iter().map(|x| x + 100.0).collect();
    let s = kaplan_meier_mean(&shifted, &d, Censoring::Right, &mut o1).unwrap();
    close(s.mean, a.mean + 100.0, 1e-12);
    close(s.variance, a.variance, 1e-9);
    let k = run_km(&shifted, &d, Censoring::Right);
    for j in 0..k.steps {
        close(k.cdf[j], right.cdf[j], 1e-13);
    }
}

#[test]
fn intervals_match_the_reference_and_stay_inside() {
    let rs = rows("iv");
    for r in &rs {
        let (c, level) = r[2].split_once('|').unwrap();
        let (cdf, var): (f64, f64) = (r[3].parse().unwrap(), r[4].parse().unwrap());
        let i = kaplan_meier_interval(cdf, var, cens(c), level.parse().unwrap()).unwrap();
        let want: f64 = r[6].parse().unwrap();
        close(if r[5] == "low" { i.low } else { i.high }, want, 1e-12);
        assert!(0.0 < i.low && i.low < cdf && cdf < i.high && i.high < 1.0);
    }
    let wide = kaplan_meier_interval(0.4_f64, 0.02, Censoring::Right, 0.99).unwrap();
    let narrow = kaplan_meier_interval(0.4_f64, 0.02, Censoring::Right, 0.5).unwrap();
    assert!(narrow.low > wide.low && narrow.high < wide.high);
    // f32 stays in f32.
    let i32_ = kaplan_meier_interval(0.4_f32, 0.02, Censoring::Left, 0.95).unwrap();
    assert!(i32_.low < 0.4 && 0.4 < i32_.high);
}

fn weight(s: &str) -> CensoredWeight {
    if s.ends_with("gehan") {
        CensoredWeight::Gehan
    } else {
        CensoredWeight::Logrank
    }
}

#[test]
fn logrank_matches_the_reference_rows() {
    let rs = rows("lr");
    for r in rs.iter().filter(|r| r[5] == "score") {
        let (x, xd) = data(&r[3]);
        let (y, yd) = data(&r[4]);
        let mut o = vec![0; x.len() + y.len()];
        let name = |f: &str| {
            rs.iter()
                .find(|q| q[1] == r[1] && q[2] == r[2] && q[5] == f)
                .unwrap()[6]
                .parse::<f64>()
                .unwrap()
        };
        let run = |a| {
            logrank_test(
                &x,
                &xd,
                &y,
                &yd,
                cens(&r[2]),
                weight(&r[2]),
                a,
                &mut vec![0; o.len()],
            )
            .unwrap()
        };
        let t = run(Alternative::TwoSided);
        close(t.score, name("score"), TOL);
        close(t.variance, name("variance"), TOL);
        close(t.statistic, name("statistic"), TOL);
        close(t.p_value, name("p_two"), 1e-12);
        close(run(Alternative::Less).p_value, name("p_less"), 1e-12);
        close(run(Alternative::Greater).p_value, name("p_greater"), 1e-12);
        // Exchange of the samples: the sign of the score and statistic changes, V stays.
        let e = logrank_test(
            &y,
            &yd,
            &x,
            &xd,
            cens(&r[2]),
            weight(&r[2]),
            Alternative::TwoSided,
            &mut o,
        )
        .unwrap();
        close(e.score, -t.score, TOL);
        close(e.statistic, -t.statistic, TOL);
        close(e.variance, t.variance, TOL);
        // Reflection: the other kind of limits, the opposite alternative, the same p-value.
        let (nx, ny): (Vec<f64>, Vec<f64>) = (
            x.iter().map(|v| -v).collect(),
            y.iter().map(|v| -v).collect(),
        );
        let other = if cens(&r[2]) == Censoring::Right {
            Censoring::Left
        } else {
            Censoring::Right
        };
        let g = logrank_test(
            &nx,
            &xd,
            &ny,
            &yd,
            other,
            weight(&r[2]),
            Alternative::Greater,
            &mut o,
        )
        .unwrap();
        let l = logrank_test(
            &x,
            &xd,
            &y,
            &yd,
            cens(&r[2]),
            weight(&r[2]),
            Alternative::Less,
            &mut o,
        )
        .unwrap();
        close(g.p_value, l.p_value, 1e-12);
    }
}

#[test]
fn gehan_without_limits_is_mann_whitney() {
    let x = [1.0_f64, 4.0, 6.5, 9.0, 3.5];
    let y = [2.0_f64, 5.0, 7.0, 8.0, 10.0, 11.0, 12.0];
    let mut o = [0; 12];
    let r = logrank_test(
        &x,
        &[true; 5],
        &y,
        &[true; 7],
        Censoring::Right,
        CensoredWeight::Gehan,
        Alternative::TwoSided,
        &mut o,
    )
    .unwrap();
    let u = mann_whitney(
        &x,
        &y,
        Alternative::TwoSided,
        Method::Asymptotic,
        false,
        &mut [0.0; 12],
    )
    .unwrap()
    .statistic;
    // U counts the pairs with x above y: the score is m n - 2 U (x smaller gives a positive score).
    close(r.score, 35.0 - 2.0 * u, TOL);
    // Ties count 1/2 in U.
    let xt = [1.0_f64, 2.0, 2.0, 5.0];
    let yt = [2.0_f64, 3.0, 5.0];
    let r = logrank_test(
        &xt,
        &[true; 4],
        &yt,
        &[true; 3],
        Censoring::Right,
        CensoredWeight::Gehan,
        Alternative::TwoSided,
        &mut [0; 7],
    )
    .unwrap();
    let u = mann_whitney(
        &xt,
        &yt,
        Alternative::TwoSided,
        Method::Asymptotic,
        false,
        &mut [0.0; 7],
    )
    .unwrap()
    .statistic;
    close(r.score, 12.0 - 2.0 * u, TOL);
}

#[test]
fn generalized_kendall_matches_the_enumeration() {
    let rs = rows("gk");
    for r in rs.iter().filter(|r| r[5] == "score") {
        let (x, xd) = data(&r[3]);
        let (y, yd) = data(&r[4]);
        let (xc, yc) = r[2].split_once('|').unwrap();
        let name = |f: &str| field(&rs, &r[1], f);
        let run = |a| generalized_kendall(&x, &xd, cens(xc), &y, &yd, cens(yc), a).unwrap();
        let t = run(Alternative::TwoSided);
        close(t.score, name("score"), TOL);
        close(t.variance, name("variance"), TOL);
        close(t.tau, name("tau"), TOL);
        close(t.statistic, name("statistic"), TOL);
        close(t.p_value, name("p_two"), 1e-12);
        close(run(Alternative::Less).p_value, name("p_less"), 1e-12);
        close(run(Alternative::Greater).p_value, name("p_greater"), 1e-12);
        assert_eq!(name("perm_mean"), 0.0, "the mean over all pairings is 0");
        // Exchange of x and y changes nothing.
        let e = generalized_kendall(&y, &yd, cens(yc), &x, &xd, cens(xc), Alternative::TwoSided)
            .unwrap();
        close(e.score, t.score, 0.0);
        close(e.variance, t.variance, TOL);
        close(e.tau, t.tau, TOL);
        // Reflection of both variables keeps S; of one variable changes its sign.
        let flip = |c: &str| {
            if cens(c) == Censoring::Right {
                Censoring::Left
            } else {
                Censoring::Right
            }
        };
        let (nx, ny): (Vec<f64>, Vec<f64>) = (
            x.iter().map(|v| -v).collect(),
            y.iter().map(|v| -v).collect(),
        );
        let both = generalized_kendall(
            &nx,
            &xd,
            flip(xc),
            &ny,
            &yd,
            flip(yc),
            Alternative::TwoSided,
        )
        .unwrap();
        close(both.score, t.score, 0.0);
        let one = generalized_kendall(&nx, &xd, flip(xc), &y, &yd, cens(yc), Alternative::TwoSided)
            .unwrap();
        close(one.score, -t.score, 0.0);
    }
}

#[test]
fn generalized_kendall_without_limits_is_tau_b() {
    let x = [1.0_f64, 2.0, 2.0, 3.0, 4.0, 4.0, 7.0];
    let y = [3.0_f64, 1.0, 4.0, 4.0, 2.0, 6.0, 5.0];
    let r = generalized_kendall(
        &x,
        &[true; 7],
        Censoring::Right,
        &y,
        &[true; 7],
        Censoring::Left,
        Alternative::TwoSided,
    )
    .unwrap();
    close(r.tau, kendall_tau_b(&x, &y).unwrap(), TOL);
}

fn invalid(r: Result<impl core::fmt::Debug, Error>, which: &str) {
    match r {
        Err(Error::InvalidInput { name, .. }) => assert_eq!(name, which),
        other => panic!("expected invalid {which}, got {other:?}"),
    }
}

#[test]
fn invalid_inputs_name_the_argument() {
    let (v, d) = ([1.0_f64, 2.0, 3.0], [true, false, true]);
    let (mut o, mut a, mut b, mut c) = ([0; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
    let r = Censoring::Right;
    invalid(
        kaplan_meier(&[], &[], r, &mut o, &mut a, &mut b, &mut c),
        "values",
    );
    invalid(
        kaplan_meier(&[1.0, f64::NAN, 2.0], &d, r, &mut o, &mut a, &mut b, &mut c),
        "values",
    );
    invalid(
        kaplan_meier(&v, &d[..2], r, &mut o, &mut a, &mut b, &mut c),
        "detected",
    );
    invalid(
        kaplan_meier(&v, &d, r, &mut o[..2], &mut a, &mut b, &mut c),
        "order",
    );
    invalid(
        kaplan_meier(&v, &d, r, &mut o, &mut a[..1], &mut b, &mut c),
        "out_values",
    );
    invalid(
        kaplan_meier(&v, &d, r, &mut o, &mut a, &mut b[..1], &mut c),
        "out_cdf",
    );
    invalid(
        kaplan_meier(&v, &d, r, &mut o, &mut a, &mut b, &mut c[..1]),
        "out_variance",
    );
    assert!(matches!(
        kaplan_meier(&v, &[false; 3], r, &mut o, &mut a, &mut b, &mut c),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        kaplan_meier_mean(&v, &[false; 3], r, &mut o),
        Err(Error::NoValue { .. })
    ));
    invalid(kaplan_meier_mean(&v, &d, r, &mut o[..1]), "order");
    invalid(kaplan_meier_at(f64::NAN, &[1.0], &[0.5], 0.0), "t");
    invalid(kaplan_meier_at(1.0, &[], &[], 0.0), "steps_values");
    invalid(kaplan_meier_at(1.0, &[1.0], &[0.5, 0.6], 0.0), "steps_cdf");
    invalid(
        kaplan_meier_at(1.0, &[1.0], &[0.5], f64::NAN),
        "below_first",
    );
    for p in [0.0, 1.0, -0.5, f64::NAN] {
        invalid(kaplan_meier_quantile(p, &[1.0], &[0.5], 0.0), "p");
    }
    invalid(kaplan_meier_interval(1.5, 0.1, r, 0.9), "cdf");
    invalid(kaplan_meier_interval(0.5, -0.1, r, 0.9), "variance");
    invalid(kaplan_meier_interval(0.5, 0.1, r, 1.0), "level");
    invalid(kaplan_meier_interval(0.5, 0.1, r, 0.0), "level");
    assert!(matches!(
        kaplan_meier_interval(0.0, 0.1, r, 0.9),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        kaplan_meier_interval(1.0, 0.1, r, 0.9),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn invalid_inputs_of_the_two_sample_functions() {
    let (v, d) = ([1.0_f64, 2.0, 3.0], [true, false, true]);
    let r = Censoring::Right;
    let w = CensoredWeight::Logrank;
    let t = Alternative::TwoSided;
    let y = [4.0_f64, 5.0];
    let mut o5 = [0; 5];
    invalid(
        logrank_test(&[], &[], &y, &[true; 2], r, w, t, &mut o5),
        "x",
    );
    invalid(
        logrank_test(&v, &d[..1], &y, &[true; 2], r, w, t, &mut o5),
        "x_detected",
    );
    invalid(logrank_test(&v, &d, &[], &[], r, w, t, &mut o5), "y");
    invalid(
        logrank_test(&v, &d, &y, &[true], r, w, t, &mut o5),
        "y_detected",
    );
    invalid(
        logrank_test(&v, &d, &y, &[true; 2], r, w, t, &mut o5[..4]),
        "order",
    );
    assert!(matches!(
        logrank_test(&v, &[false; 3], &y, &[false; 2], r, w, t, &mut o5),
        Err(Error::NoValue { .. })
    ));
    let k =
        |x: &[f64], xd: &[bool], y: &[f64], yd: &[bool]| generalized_kendall(x, xd, r, y, yd, r, t);
    invalid(k(&v[..2], &d[..2], &v[..2], &d[..2]), "x");
    invalid(k(&v, &d[..2], &v, &d), "x_detected");
    invalid(k(&v, &d, &v[..2], &d[..2]), "y");
    invalid(k(&v, &d, &[1.0, 2.0, f64::INFINITY], &d), "y");
    invalid(k(&v, &d, &v, &d[..2]), "y_detected");
    // Limits only, or a constant variable: no value.
    assert!(matches!(
        k(&v, &[false; 3], &v, &d),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        k(&v, &d, &[2.0; 3], &d),
        Err(Error::NoValue { .. })
    ));
}
