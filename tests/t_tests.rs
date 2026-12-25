//! Given the oracle rows of `tests/data/t_tests.tsv`, when each t test runs, then it agrees within the stated tolerance.
use ricemath_descriptive_stats::{
    Error, TTestResult, Variances, cohen_d, hedges_g, t_test_one_sample,
    t_test_one_sample_from_summary, t_test_paired, t_test_two_sample,
    t_test_two_sample_from_summary,
};

type Res = Result<(), Box<dyn core::error::Error>>;

fn list(s: &str) -> Result<Vec<f64>, core::num::ParseFloatError> {
    s.split(',')
        .filter(|v| !v.is_empty())
        .map(str::parse)
        .collect()
}

fn near(got: f64, want: f64, tol: f64, scale: f64, what: &str, line: &str) {
    assert!(
        (got - want).abs() <= tol * scale + 1e-300,
        "{what}: got {got}, want {want}, tol {tol}: {line}"
    );
}

fn check(r: &TTestResult<f64>, f: &[&str], line: &str) -> Res {
    let v: Vec<f64> = f.iter().map(|s| s.parse()).collect::<Result<_, _>>()?;
    let [t, df, p2, pl, pg, est, se, lo, hi] = v.as_slice() else {
        return Err("fields".into());
    };
    let hw = (hi - lo) / 2.0;
    let scale = est.abs() + hw;
    near(r.statistic, *t, 1e-12, t.abs().max(1e-3), "statistic", line);
    near(r.df, *df, 1e-12, df.abs(), "df", line);
    near(r.p_two_sided, *p2, 1e-10, p2.abs(), "p_two_sided", line);
    near(r.p_less, *pl, 1e-10, pl.abs(), "p_less", line);
    near(r.p_greater, *pg, 1e-10, pg.abs(), "p_greater", line);
    near(r.estimate, *est, 1e-10, scale, "estimate", line);
    near(
        r.standard_error,
        *se,
        1e-10,
        se.abs(),
        "standard_error",
        line,
    );
    near(r.ci_low, *lo, 1e-10, scale, "ci_low", line);
    near(r.ci_high, *hi, 1e-10, scale, "ci_high", line);
    Ok(())
}

fn summary(s: &str) -> Result<(f64, f64, usize), Box<dyn core::error::Error>> {
    let p: Vec<&str> = s.split(',').collect();
    let [m, sd, n] = p.as_slice() else {
        return Err("summary".into());
    };
    Ok((m.parse()?, sd.parse()?, n.parse()?))
}

#[test]
fn rows_agree_with_the_oracle() -> Res {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/t_tests.tsv"
    ))?;
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let [kind, xs, ys, mu0, var, conf, rest @ ..] = c.as_slice() else {
            return Err("row shape".into());
        };
        let (mu0, conf): (f64, f64) = (mu0.parse()?, conf.parse()?);
        let v = if *var == "welch" {
            Variances::Welch
        } else {
            Variances::Pooled
        };
        match *kind {
            "t_test_one_sample" => check(&t_test_one_sample(&list(xs)?, mu0, conf)?, rest, line)?,
            "t_test_paired" => check(&t_test_paired(&list(xs)?, &list(ys)?, conf)?, rest, line)?,
            "t_test_two_sample" => check(
                &t_test_two_sample(&list(xs)?, &list(ys)?, v, conf)?,
                rest,
                line,
            )?,
            "t_test_one_sample_from_summary" => {
                let (m, sd, n) = summary(xs)?;
                check(
                    &t_test_one_sample_from_summary(m, sd, n, mu0, conf)?,
                    rest,
                    line,
                )?;
            }
            "t_test_two_sample_from_summary" => {
                let ((m1, s1, n1), (m2, s2, n2)) = (summary(xs)?, summary(ys)?);
                check(
                    &t_test_two_sample_from_summary(m1, s1, n1, m2, s2, n2, v, conf)?,
                    rest,
                    line,
                )?;
            }
            k => {
                let want: f64 = rest.first().ok_or("value")?.parse()?;
                let got = if k == "cohen_d" {
                    cohen_d(&list(xs)?, &list(ys)?)?
                } else {
                    hedges_g(&list(xs)?, &list(ys)?)?
                };
                near(got, want, 1e-12, want.abs(), k, line);
            }
        }
        count += 1;
    }
    assert!(count >= 200, "rows: {count}");
    Ok(())
}

#[test]
fn nist_auto83b_summary_numbers() -> Res {
    let args = (20.14458, 6.41470, 249, 30.48101, 6.10771, 79);
    let (a, b, c, d, e, f) = args;
    let p = t_test_two_sample_from_summary(a, b, c, d, e, f, Variances::Pooled, 0.95)?;
    near(p.statistic, -12.62059, 1e-5, 12.62059, "NIST T", "pooled");
    assert!((p.df - 326.0).abs() < 1e-12);
    near(
        p.statistic,
        -12.620_585_00,
        1e-9,
        12.62,
        "computed pooled T",
        "pooled",
    );
    let w = t_test_two_sample_from_summary(a, b, c, d, e, f, Variances::Welch, 0.95)?;
    near(
        w.statistic,
        -12.946_267_565_658_848,
        1e-9,
        12.9,
        "Welch T",
        "welch",
    );
    near(
        w.df,
        136.874_990_093_693_7,
        1e-9,
        136.9,
        "Welch df",
        "welch",
    );
    // The 95 % interval of the pooled test uses the critical value 1.9673 of the handbook.
    let half = (p.ci_high - p.ci_low) / 2.0;
    near(
        half / p.standard_error,
        1.9673,
        1e-4,
        1.97,
        "critical value",
        "pooled",
    );
    Ok(())
}

fn name(r: Result<TTestResult<f64>, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "NoValue",
        _ => "ok",
    }
}

#[test]
fn invalid_one_sample_and_paired_inputs_name_the_argument() {
    let x = [1.0_f64, 2.0, 4.0];
    assert_eq!(name(t_test_one_sample(&[1.0], 0.0, 0.95)), "x");
    assert_eq!(name(t_test_one_sample(&[1.0, f64::NAN], 0.0, 0.95)), "x");
    assert_eq!(name(t_test_one_sample(&x, f64::INFINITY, 0.95)), "mu0");
    assert_eq!(name(t_test_one_sample(&x, 0.0, 1.0)), "confidence");
    assert_eq!(name(t_test_one_sample(&x, 0.0, 0.0)), "confidence");
    assert_eq!(name(t_test_one_sample(&x, 0.0, f64::NAN)), "confidence");
    assert_eq!(name(t_test_one_sample(&[2.0, 2.0], 0.0, 0.9)), "NoValue");
    assert_eq!(name(t_test_paired(&x, &[1.0, 2.0], 0.9)), "y");
    assert_eq!(name(t_test_paired(&x, &x, 0.9)), "NoValue");
}

#[test]
fn invalid_two_sample_inputs_name_the_argument() {
    let x = [1.0_f64, 2.0, 4.0];
    let c = [3.0, 3.0];
    assert_eq!(
        name(t_test_two_sample(&x, &[1.0], Variances::Welch, 0.9)),
        "y"
    );
    assert_eq!(
        name(t_test_two_sample(&[1.0], &x, Variances::Pooled, 0.9)),
        "x"
    );
    assert_eq!(
        name(t_test_two_sample(&x, &x, Variances::Pooled, 1.5)),
        "confidence"
    );
    assert_eq!(
        name(t_test_two_sample(&c, &c, Variances::Welch, 0.9)),
        "NoValue"
    );
    assert!(cohen_d(&x, &[1.0]).is_err());
    assert!(hedges_g(&c, &c).is_err());
}

#[test]
fn invalid_summary_inputs_name_the_argument() {
    let one = |m, s, n, c| name(t_test_one_sample_from_summary(m, s, n, 0.0, c));
    assert_eq!(one(1.0, 1.0, 1, 0.9), "n");
    assert_eq!(one(1.0, -1.0, 5, 0.9), "sd");
    assert_eq!(one(f64::NAN, 1.0, 5, 0.9), "mean");
    assert_eq!(one(1.0, 0.0, 5, 0.9), "NoValue");
    let two = |m1, s1, n1, m2, s2, n2, c| {
        name(t_test_two_sample_from_summary(
            m1,
            s1,
            n1,
            m2,
            s2,
            n2,
            Variances::Welch,
            c,
        ))
    };
    assert_eq!(two(1.0, 1.0, 1, 2.0, 1.0, 5, 0.9), "n1");
    assert_eq!(two(1.0, 1.0, 5, 2.0, 1.0, 1, 0.9), "n2");
    assert_eq!(two(f64::NAN, 1.0, 5, 2.0, 1.0, 5, 0.9), "mean1");
    assert_eq!(two(1.0, f64::NAN, 5, 2.0, 1.0, 5, 0.9), "sd1");
    assert_eq!(two(1.0, 1.0, 5, f64::INFINITY, 1.0, 5, 0.9), "mean2");
    assert_eq!(two(1.0, 1.0, 5, 2.0, -1.0, 5, 0.9), "sd2");
    assert_eq!(two(1.0, 1.0, 5, 2.0, 1.0, 5, 2.0), "confidence");
    assert_eq!(two(1.0, 0.0, 5, 2.0, 0.0, 5, 0.9), "NoValue");
}

#[test]
fn f32_runs_and_welch_df_is_not_whole() -> Res {
    let r = t_test_two_sample(
        &[1.0_f32, 2.0, 4.0, 8.0],
        &[3.0, 3.5, 4.0],
        Variances::Welch,
        0.95,
    )?;
    assert!(r.df.fract() != 0.0);
    assert!(r.p_two_sided > 0.0 && r.p_two_sided <= 1.0);
    Ok(())
}
