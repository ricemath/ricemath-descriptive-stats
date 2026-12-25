//! Given the common reference files, when the C exports of the t tests, ANOVA, Kruskal-Wallis and
//! variance tests run, then they agree with the reference within the tolerance of the Rust tests.
#![cfg(test)]
use ricemath_descriptive_stats_capi as c;

type Res = Result<(), Box<dyn core::error::Error>>;

fn read(path: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR")))
}
fn list(s: &str) -> Result<Vec<f64>, core::num::ParseFloatError> {
    s.split(',').map(str::parse).collect()
}
fn near(got: f64, want: f64, tol: f64, scale: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol * scale,
        "{what}: got {got}, want {want}"
    );
}
fn groups(s: &str) -> Result<(Vec<f64>, Vec<usize>), core::num::ParseFloatError> {
    let mut flat = Vec::new();
    let mut sizes = Vec::new();
    for g in s.split(';') {
        let v = list(g)?;
        sizes.push(v.len());
        flat.extend(v);
    }
    Ok((flat, sizes))
}
fn detail() -> c::RmStatsErrorDetail {
    c::RmStatsErrorDetail::default()
}

#[test]
fn t_tests_agree_with_the_reference_file() -> Res {
    let text = read("tests/data/t_tests.tsv")?;
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let [kind, xs, ys, mu0, var, conf, rest @ ..] = f.as_slice() else {
            return Err("row shape".into());
        };
        let (mu0, conf): (f64, f64) = (mu0.parse()?, conf.parse()?);
        let v = i32::from(*var == "welch");
        let mut out = c::RmStatsTTestResult::default();
        let mut d = detail();
        let summary = |s: &str| -> Result<(f64, f64, usize), Box<dyn core::error::Error>> {
            let p: Vec<&str> = s.split(',').collect();
            Ok((p[0].parse()?, p[1].parse()?, p[2].parse()?))
        };
        // SAFETY: every pointer refers to a live buffer of the stated length.
        let code = unsafe {
            match *kind {
                "t_test_one_sample" => {
                    let x = list(xs)?;
                    c::rm_stats_t_test_one_sample(
                        x.as_ptr(),
                        x.len(),
                        mu0,
                        conf,
                        &raw mut out,
                        &raw mut d,
                    )
                }
                "t_test_paired" | "t_test_two_sample" => {
                    let (x, y) = (list(xs)?, list(ys)?);
                    if *kind == "t_test_paired" {
                        c::rm_stats_t_test_paired(
                            x.as_ptr(),
                            x.len(),
                            y.as_ptr(),
                            y.len(),
                            conf,
                            &raw mut out,
                            &raw mut d,
                        )
                    } else {
                        c::rm_stats_t_test_two_sample(
                            x.as_ptr(),
                            x.len(),
                            y.as_ptr(),
                            y.len(),
                            v,
                            conf,
                            &raw mut out,
                            &raw mut d,
                        )
                    }
                }
                "t_test_one_sample_from_summary" => {
                    let (m, s, n) = summary(xs)?;
                    c::rm_stats_t_test_one_sample_from_summary(
                        m,
                        s,
                        n,
                        mu0,
                        conf,
                        &raw mut out,
                        &raw mut d,
                    )
                }
                "t_test_two_sample_from_summary" => {
                    let ((m1, s1, n1), (m2, s2, n2)) = (summary(xs)?, summary(ys)?);
                    c::rm_stats_t_test_two_sample_from_summary(
                        m1,
                        s1,
                        n1,
                        m2,
                        s2,
                        n2,
                        v,
                        conf,
                        &raw mut out,
                        &raw mut d,
                    )
                }
                k => {
                    let (x, y) = (list(xs)?, list(ys)?);
                    let want: f64 = rest[0].parse()?;
                    let mut got = 0.0;
                    let code = if k == "cohen_d" {
                        c::rm_stats_cohen_d(
                            x.as_ptr(),
                            x.len(),
                            y.as_ptr(),
                            y.len(),
                            &raw mut got,
                            &raw mut d,
                        )
                    } else {
                        c::rm_stats_hedges_g(
                            x.as_ptr(),
                            x.len(),
                            y.as_ptr(),
                            y.len(),
                            &raw mut got,
                            &raw mut d,
                        )
                    };
                    assert_eq!(code, 0, "{line}");
                    near(got, want, 1e-12, want.abs(), k);
                    count += 1;
                    continue;
                }
            }
        };
        assert_eq!(code, 0, "{line}");
        let w: Vec<f64> = rest.iter().map(|s| s.parse()).collect::<Result<_, _>>()?;
        let scale = w[5].abs() + (w[8] - w[7]) / 2.0;
        near(
            out.statistic,
            w[0],
            1e-12,
            w[0].abs().max(1e-3),
            "statistic",
        );
        near(out.df, w[1], 1e-12, w[1].abs(), "df");
        near(out.p_two_sided, w[2], 1e-10, w[2].abs(), "p_two_sided");
        near(out.p_less, w[3], 1e-10, w[3].abs(), "p_less");
        near(out.p_greater, w[4], 1e-10, w[4].abs(), "p_greater");
        near(out.estimate, w[5], 1e-10, scale, "estimate");
        near(
            out.standard_error,
            w[6],
            1e-10,
            w[6].abs(),
            "standard_error",
        );
        near(out.ci_low, w[7], 1e-10, scale, "ci_low");
        near(out.ci_high, w[8], 1e-10, scale, "ci_high");
        count += 1;
    }
    assert!(count >= 200, "rows: {count}");
    Ok(())
}

#[test]
fn anova_and_kruskal_wallis_agree_with_the_reference_file() -> Res {
    let text = read("tests/fixtures/anova.tsv")?;
    let (mut a, mut k) = (0, 0);
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        // A column that holds no number (a dash) becomes NaN and is not compared.
        let w: Vec<f64> = f[2..]
            .iter()
            .map(|s| s.parse().unwrap_or(f64::NAN))
            .collect();
        let mut d = detail();
        match f[0] {
            "anova_one_way" => {
                let (v, sizes) = groups(f[1])?;
                let mut out = c::RmStatsAnovaResult::default();
                // SAFETY: every pointer refers to a live buffer of the stated length.
                let code = unsafe {
                    c::rm_stats_anova_one_way(
                        v.as_ptr(),
                        v.len(),
                        sizes.as_ptr(),
                        sizes.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(code, 0, "{line}");
                near(out.ss_between, w[0], 1e-11, w[0].abs(), "ssb");
                near(out.ss_within, w[1], 1e-11, w[1].abs(), "ssw");
                near(out.f, w[2], 1e-11, w[2].abs(), "f");
                near(out.p_value, w[3], 1e-9, w[3].abs(), "p");
                a += 1;
            }
            "anova_one_way_from_summary" => {
                let parts: Vec<&str> = f[1].split(';').collect();
                let n: Vec<usize> = parts[0]
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<_, _>>()?;
                let (mean, sd) = (list(parts[1])?, list(parts[2])?);
                let mut out = c::RmStatsAnovaResult::default();
                // SAFETY: every pointer refers to a live buffer of the stated length.
                let code = unsafe {
                    c::rm_stats_anova_one_way_from_summary(
                        n.as_ptr(),
                        mean.as_ptr(),
                        sd.as_ptr(),
                        n.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(code, 0, "{line}");
                near(out.ss_between, w[0], 1e-11, w[0].abs(), "ssb");
                near(out.f, w[2], 1e-11, w[2].abs(), "f");
                near(out.p_value, w[3], 1e-9, w[3].abs(), "p");
                a += 1;
            }
            _ => {
                let (v, sizes) = groups(f[1])?;
                let mut scratch = vec![0.0; 2 * v.len()];
                let mut order = vec![0_usize; v.len()];
                let mut out = c::RmStatsKruskalWallisResult::default();
                // SAFETY: every pointer refers to a live buffer of the stated length.
                let code = unsafe {
                    c::rm_stats_kruskal_wallis(
                        v.as_ptr(),
                        v.len(),
                        sizes.as_ptr(),
                        sizes.len(),
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        order.as_mut_ptr(),
                        order.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(code, 0, "{line}");
                assert!(
                    (out.h - w[0]).abs() <= 1e-11 * w[0].abs() || out.h == 0.0,
                    "h {line}"
                );
                near(out.tie_correction, w[1], 1e-11, w[1].abs(), "tie");
                assert!(
                    (out.p_value - w[2]).abs() <= 1e-9 * w[2].abs() + 1e-14,
                    "p {line}"
                );
                k += 1;
            }
        }
    }
    assert!(a >= 30 && k >= 30, "rows: {a} {k}");
    Ok(())
}

#[test]
fn variance_tests_agree_with_the_reference_file() -> Res {
    let text = read("tests/fixtures/variance_tests.tsv")?;
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        let (v, sizes) = groups(f[2])?;
        let want = |i: usize| f[3 + i].parse::<f64>();
        let mut d = detail();
        let n = v.len();
        let mut work = vec![0.0; n];
        match f[0] {
            "ftest" => {
                let (x, y) = (
                    list(f[2].split(';').next().ok_or("x")?)?,
                    list(f[2].split(';').nth(1).ok_or("y")?)?,
                );
                let mut out = c::RmStatsFTestResult::default();
                // SAFETY: every pointer refers to a live buffer of the stated length.
                let code = unsafe {
                    c::rm_stats_f_test_variances(
                        x.as_ptr(),
                        x.len(),
                        y.as_ptr(),
                        y.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(code, 0);
                near(out.statistic, want(0)?, 1e-11, want(0)?.abs(), "F");
                near(out.p_less, want(3)?, 1e-9, want(3)?.abs(), "p_less");
                near(out.p_greater, want(4)?, 1e-9, want(4)?.abs(), "p_greater");
            }
            "bartlett" => {
                let mut out = c::RmStatsBartlettResult::default();
                // SAFETY: every pointer refers to a live buffer of the stated length.
                let code = unsafe {
                    c::rm_stats_bartlett(
                        v.as_ptr(),
                        n,
                        sizes.as_ptr(),
                        sizes.len(),
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(code, 0);
                near(out.statistic, want(0)?, 1e-11, want(0)?.abs(), "T");
                near(out.p, want(3)?, 1e-9, want(3)?.abs(), "p");
            }
            _ => {
                let (code_centre, trim) = match f[1] {
                    "mean" => (0, 0.0),
                    "median" => (1, 0.0),
                    "trim:1/4" => (2, 0.25),
                    _ => (2, 0.1),
                };
                let mut out = c::RmStatsLeveneResult::default();
                // SAFETY: every pointer refers to a live buffer of the stated length.
                let code = unsafe {
                    c::rm_stats_levene(
                        v.as_ptr(),
                        n,
                        sizes.as_ptr(),
                        sizes.len(),
                        code_centre,
                        trim,
                        work.as_mut_ptr(),
                        n,
                        &raw mut out,
                        &raw mut d,
                    )
                };
                assert_eq!(code, 0);
                near(out.statistic, want(0)?, 1e-11, want(0)?.abs(), "W");
                near(out.p, want(3)?, 1e-9, want(3)?.abs(), "p");
                if code_centre == 1 {
                    let mut bf = c::RmStatsLeveneResult::default();
                    // SAFETY: every pointer refers to a live buffer of the stated length.
                    let code = unsafe {
                        c::rm_stats_brown_forsythe(
                            v.as_ptr(),
                            n,
                            sizes.as_ptr(),
                            sizes.len(),
                            work.as_mut_ptr(),
                            n,
                            &raw mut bf,
                            &raw mut d,
                        )
                    };
                    assert_eq!((code, bf), (0, out));
                }
            }
        }
        count += 1;
    }
    assert!(count >= 70, "rows: {count}");
    Ok(())
}

#[test]
fn invalid_input_gives_a_code_and_a_detail() {
    let x = [1.0_f64];
    let mut out = c::RmStatsTTestResult::default();
    let mut d = detail();
    // SAFETY: every pointer refers to a live buffer of the stated length.
    let code = unsafe {
        c::rm_stats_t_test_one_sample(x.as_ptr(), 1, 0.0, 0.95, &raw mut out, &raw mut d)
    };
    assert_eq!(code, c::RM_STATS_INVALID_INPUT + 256);
    assert_eq!(d.code, code);
    assert_eq!(out, c::RmStatsTTestResult::default());
    // Sizes that do not add up to the number of values.
    let (v, sizes) = ([1.0_f64, 2.0, 3.0], [1_usize, 1]);
    let mut a = c::RmStatsAnovaResult::default();
    // SAFETY: every pointer refers to a live buffer of the stated length.
    let code = unsafe {
        c::rm_stats_anova_one_way(v.as_ptr(), 3, sizes.as_ptr(), 2, &raw mut a, &raw mut d)
    };
    assert_eq!(code & 0xff, c::RM_STATS_INVALID_INPUT);
    // A null output pointer is reported and not written.
    // SAFETY: the null output is detected before any write.
    let code = unsafe {
        c::rm_stats_anova_one_way(
            v.as_ptr(),
            3,
            sizes.as_ptr(),
            2,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(code & 0xff, c::RM_STATS_NULL_POINTER);
}
