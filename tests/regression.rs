//! Linear regression: exact-rational oracle replay (f64 and f32) and independent properties.
use ricemath_descriptive_stats::regression::{
    Band, FitSummary, LineFit, OriginFit, fit_work_len, linear_band, linear_fit, linear_fit_origin,
    linear_fit_weighted, multi_fit, poly_fit, theil_sen, theil_sen_work_len,
};
use ricemath_descriptive_stats::{Error, Float};

fn len_f64(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}

type Out = Vec<(&'static str, f64)>;

fn numbers<T: Float>(text: &str) -> Vec<T> {
    if text == "-" {
        return Vec::new();
    }
    text.split(',')
        .map(|v| T::from_f64(v.parse().unwrap_or(f64::NAN)))
        .collect()
}

fn line<T: Float>(f: &LineFit<T>) -> Out {
    vec![
        ("slope", f.slope.to_f64()),
        ("intercept", f.intercept.to_f64()),
        ("slope_se", f.slope_se.to_f64()),
        ("intercept_se", f.intercept_se.to_f64()),
        ("covariance", f.covariance.to_f64()),
        ("r_squared", f.r_squared.to_f64()),
        ("residual_sd", f.residual_sd.to_f64()),
        ("t_slope", f.t_slope.to_f64()),
        ("p_slope", f.p_slope.to_f64()),
        ("df", f.df.to_f64()),
    ]
}

fn qr<T: Float>(s: &FitSummary<T>, c: &[T], se: &[T]) -> Out {
    const NAMES: [(&str, &str); 5] = [
        ("c0", "se0"),
        ("c1", "se1"),
        ("c2", "se2"),
        ("c3", "se3"),
        ("c4", "se4"),
    ];
    let mut out: Out = Vec::new();
    for (i, (a, b)) in NAMES.iter().enumerate().take(c.len()) {
        out.push((a, c[i].to_f64()));
        out.push((b, se[i].to_f64()));
    }
    out.push(("r_squared", s.r_squared.to_f64()));
    out.push(("residual_sd", s.residual_sd.to_f64()));
    out.push(("df", s.df.to_f64()));
    out
}

fn origin_out<T: Float>(f: &OriginFit<T>) -> Out {
    vec![
        ("slope", f.slope.to_f64()),
        ("slope_se", f.slope_se.to_f64()),
        ("r_squared", f.r_squared.to_f64()),
        ("residual_sd", f.residual_sd.to_f64()),
        ("t_slope", f.t_slope.to_f64()),
        ("p_slope", f.p_slope.to_f64()),
        ("df", f.df.to_f64()),
    ]
}

fn band_out<T: Float>(b: &Band<T>) -> Out {
    vec![
        ("estimate", b.estimate.to_f64()),
        ("conf_lower", b.conf_lower.to_f64()),
        ("conf_upper", b.conf_upper.to_f64()),
        ("pred_lower", b.pred_lower.to_f64()),
        ("pred_upper", b.pred_upper.to_f64()),
    ]
}

fn run<T: Float>(function: &str, x: &[T], y: &[T], aux: &str) -> Result<Out, Error> {
    let parts: Vec<&str> = aux.split([',', '|']).collect();
    let num = |i: usize| {
        parts
            .get(i)
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(f64::NAN)
    };
    let index = |i: usize| {
        parts
            .get(i)
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
    };
    let index = |i: usize| {
        parts
            .get(i)
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
    };
    match function {
        "linear_fit" => Ok(line(&linear_fit(x, y)?)),
        "linear_fit_weighted" => Ok(line(&linear_fit_weighted(x, y, &numbers::<T>(aux))?)),
        "linear_fit_origin" => linear_fit_origin(x, y).map(|f| origin_out(&f)),
        "linear_band" => {
            linear_band(x, y, T::from_f64(num(0)), T::from_f64(num(1))).map(|b| band_out(&b))
        }
        "poly_fit" => {
            let degree = parts
                .first()
                .and_then(|d| d.parse::<usize>().ok())
                .unwrap_or(0);
            let p = degree + 1;
            let mut work = vec![T::ZERO; fit_work_len(x.len(), p)];
            let (mut c, mut se) = (vec![T::ZERO; p], vec![T::ZERO; p]);
            let s = poly_fit(
                x,
                y,
                degree,
                T::from_f64(num(1)),
                &mut work,
                &mut c,
                &mut se,
            )?;
            Ok(qr(&s, &c, &se))
        }
        "multi_fit" => {
            let (cols, flat) = aux.split_once('|').unwrap_or(("0", "-"));
            let p = cols.parse::<usize>().unwrap_or(0);
            let design = numbers::<T>(flat);
            let mut work = vec![T::ZERO; fit_work_len(y.len(), p)];
            let (mut c, mut se) = (vec![T::ZERO; p], vec![T::ZERO; p]);
            let s = multi_fit(&design, p, y, &mut work, &mut c, &mut se)?;
            Ok(qr(&s, &c, &se))
        }
        "theil_sen" => {
            let mut work = vec![T::ZERO; theil_sen_work_len(x.len())];
            let t = theil_sen(x, y, T::from_f64(num(0)), &mut work)?;
            Ok(vec![
                ("slope", t.slope.to_f64()),
                ("intercept", t.intercept.to_f64()),
                ("slope_lower", t.slope_lower.to_f64()),
                ("slope_upper", t.slope_upper.to_f64()),
            ])
        }
        "fit_work_len" => Ok(vec![("len", len_f64(fit_work_len(index(0), index(1))))]),
        "theil_sen_work_len" => Ok(vec![("len", len_f64(theil_sen_work_len(index(0))))]),
        other => panic!("unknown function {other}"),
    }
}

fn replay<T: Float>(table: &str) {
    let (mut valid, mut errors) = (0, 0);
    for row in table.lines().filter(|r| !r.starts_with('#')) {
        let f: Vec<&str> = row.split('\t').collect();
        assert_eq!(f.len(), 6, "{row}");
        let (x, y) = (numbers::<T>(f[1]), numbers::<T>(f[2]));
        let result = run(f[0], &x, &y, f[3]);
        if f[4] == "-" {
            valid += 1;
            let out = result.unwrap_or_else(|e| panic!("{row}: {e}"));
            for item in f[5].split(';') {
                let q: Vec<&str> = item.split(':').collect();
                let (o, scale, k): (f64, f64, f64) = (
                    q[1].parse().unwrap(),
                    q[2].parse().unwrap(),
                    q[3].parse().unwrap(),
                );
                let got = out
                    .iter()
                    .find(|(n, _)| *n == q[0])
                    .unwrap_or_else(|| panic!("{row}: {}", q[0]))
                    .1;
                assert!(
                    (got - o).abs() <= k * T::EPSILON.to_f64() * scale,
                    "{} {}: got {got} want {o} bound {}",
                    f[0],
                    q[0],
                    k * T::EPSILON.to_f64() * scale
                );
            }
        } else {
            errors += 1;
            let got = match result {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".to_owned(),
                _ => "unexpected result".to_owned(),
            };
            assert_eq!(got, f[4], "{row}");
        }
    }
    assert!(valid >= 34 && errors >= 35, "{valid} {errors}");
}

#[test]
fn oracle_and_errors_f64() {
    replay::<f64>(include_str!("data/regression.tsv"));
}

#[test]
fn oracle_and_errors_f32() {
    replay::<f32>(include_str!("data/regression.tsv"));
}

fn near<T: Float>(a: T, b: T, k: f64) {
    assert!(
        (a - b).abs().to_f64() <= k * T::EPSILON.to_f64() * (1.0 + b.abs().to_f64()),
        "{a} != {b}"
    );
}

fn properties<T: Float>() {
    let x = [2001.0, 2002.0, 2004.0, 2007.0, 2011.0, 2012.0].map(T::from_f64);
    let y = [3.5, 4.0, 6.25, 8.0, 12.5, 12.0].map(T::from_f64);
    let plain = linear_fit(&x, &y).unwrap();
    let w = linear_fit_weighted(&x, &y, &[T::from_f64(3.0); 6]).unwrap();
    for (a, b) in [
        (w.slope, plain.slope),
        (w.intercept, plain.intercept),
        (w.slope_se, plain.slope_se),
        (w.intercept_se, plain.intercept_se),
        (w.r_squared, plain.r_squared),
        (w.p_slope, plain.p_slope),
    ] {
        near(a, b, 256.0);
    }
    // A point with weight 0 is the same as no point.
    let w0 = linear_fit_weighted(&x, &y, &[1.0, 1.0, 1.0, 0.0, 1.0, 1.0].map(T::from_f64)).unwrap();
    let skip = linear_fit(
        &[x[0], x[1], x[2], x[4], x[5]],
        &[y[0], y[1], y[2], y[4], y[5]],
    )
    .unwrap();
    near(w0.slope, skip.slope, 256.0);
    near(w0.slope_se, skip.slope_se, 256.0);
    // A polynomial of degree 1 is the straight line; `center` does not change the fitted line.
    let (mut work, mut c, mut se) = ([T::ZERO; 64], [T::ZERO; 2], [T::ZERO; 2]);
    let s = poly_fit(&x, &y, 1, T::from_f64(2006.0), &mut work, &mut c, &mut se).unwrap();
    near(c[1], plain.slope, 256.0);
    near(se[1], plain.slope_se, 256.0);
    near(s.r_squared, plain.r_squared, 256.0);
    // The band at the mean x has the smallest width; the prediction band is wider.
    let b = linear_band(&x, &y, T::from_f64(2006.0), T::from_f64(0.95)).unwrap();
    assert!(b.pred_upper > b.conf_upper && b.conf_upper > b.estimate);
    // Larger level, wider band.
    let b99 = linear_band(&x, &y, T::from_f64(2006.0), T::from_f64(0.99)).unwrap();
    assert!(b99.conf_upper > b.conf_upper);
    // Origin: y = 2 x exactly except one point.
    let o = linear_fit_origin(
        &[1.0, 2.0, 3.0].map(T::from_f64),
        &[2.0, 4.0, 6.5].map(T::from_f64),
    )
    .unwrap();
    assert!(o.p_slope < T::from_f64(0.01));
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn exact_fit_has_infinite_t_and_zero_p() {
    let f = linear_fit(&[1.0_f64, 2.0, 3.0, 4.0], &[3.0, 5.0, 7.0, 9.0]).unwrap();
    assert!(f.t_slope.is_infinite() && f.p_slope == 0.0 && f.slope_se == 0.0);
}

#[test]
fn work_and_output_slices_are_checked() {
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [1.0, 3.0, 2.0, 5.0, 4.0];
    let (mut c, mut se) = ([0.0; 3], [0.0; 3]);
    let named = |r: Result<FitSummary<f64>, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "other",
    };
    assert_eq!(
        named(poly_fit(&x, &y, 2, 0.0, &mut [0.0; 5], &mut c, &mut se)),
        "work"
    );
    assert_eq!(
        named(poly_fit(
            &x,
            &y,
            2,
            0.0,
            &mut [0.0; 64],
            &mut [0.0; 2],
            &mut se
        )),
        "coef"
    );
    assert_eq!(
        named(poly_fit(
            &x,
            &y,
            2,
            0.0,
            &mut [0.0; 64],
            &mut c,
            &mut [0.0; 2]
        )),
        "se"
    );
    let design: Vec<f64> = x.iter().flat_map(|&t| [1.0, t]).collect();
    assert_eq!(
        named(multi_fit(&design, 2, &y, &mut [0.0; 3], &mut c, &mut se)),
        "work"
    );
    let mut small = [0.0; 3];
    assert!(matches!(
        theil_sen(&x, &y, 0.9, &mut small),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert_eq!(fit_work_len(usize::MAX, 2), usize::MAX);
}

#[test]
fn nearly_collinear_and_far_x() {
    // x near 2000 and a degree-2 fit about the mean keeps its digits (checked against the oracle rows too).
    let x: Vec<f64> = (0..30).map(|i| 2000.0 + f64::from(i)).collect();
    let y: Vec<f64> = x
        .iter()
        .map(|v| 0.5 * (v - 2014.5) * (v - 2014.5) + 3.0)
        .collect();
    let (mut work, mut c, mut se) = ([0.0; 256], [0.0; 3], [0.0; 3]);
    poly_fit(&x, &y, 2, 2014.5, &mut work, &mut c, &mut se).unwrap_or_else(|_| panic!());
    assert!((c[0] - 3.0).abs() < 1e-9 && c[1].abs() < 1e-9 && (c[2] - 0.5).abs() < 1e-12);
}
