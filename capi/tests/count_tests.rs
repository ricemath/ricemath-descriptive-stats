//! Given the reference files of tests/fixtures, the C exports of the count tests and the p-value
//! adjustments agree with the reference values within the tolerances of the Rust tests.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_descriptive_stats_capi as c;

type Res = Result<(), Box<dyn core::error::Error>>;

fn file(name: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(format!(
        "{}/../tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
}

fn rows(text: &str, kind: &str) -> Vec<Vec<String>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|r| r[0] == kind)
        .collect()
}

fn counts(s: &str) -> Result<Vec<u64>, core::num::ParseIntError> {
    s.split(',').map(str::parse).collect()
}

fn stat_ok(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-12 * want.abs().max(1e-300)
}

fn p_ok(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-10 * want.abs() + 1e-300
}

fn table(a: &str) -> Result<(usize, usize, Vec<u64>), Box<dyn core::error::Error>> {
    let v = counts(a)?;
    Ok((
        usize::try_from(v[0])?,
        usize::try_from(v[1])?,
        v[2..].to_vec(),
    ))
}

#[test]
fn tables_match_reference() -> Res {
    let text = file("categorical.tsv")?;
    for r in rows(&text, "indep") {
        let (nr, nc, t) = table(&r[1])?;
        // The last field is the Yates flag: the table args of "indep" end with it.
        let (yates, t) = (t[t.len() - 1], &t[..t.len() - 1]);
        let mut out = c::RmStatsCategorical::<f64>::default();
        // SAFETY: valid buffers of the stated lengths; detail may be null.
        let code = unsafe {
            c::rm_stats_chi_square_independence(
                t.as_ptr(),
                nr,
                nc,
                i32::try_from(yates)?,
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(code, 0, "{}", r[1]);
        assert!(stat_ok(out.statistic, r[2].parse()?), "{}", r[1]);
        assert!(p_ok(out.p_value, r[4].parse()?), "{}", r[1]);
        assert!(stat_ok(out.min_expected, r[5].parse()?), "{}", r[1]);
    }
    for r in rows(&text, "gindep") {
        let (nr, nc, t) = table(&r[1])?;
        let mut out = c::RmStatsCategorical::<f64>::default();
        // SAFETY: as above.
        let code = unsafe {
            c::rm_stats_g_test_independence(t.as_ptr(), nr, nc, &raw mut out, null_mut())
        };
        assert_eq!(code, 0);
        assert!(
            stat_ok(out.statistic, r[2].parse()?) && p_ok(out.p_value, r[4].parse()?),
            "{}",
            r[1]
        );
    }
    for r in rows(&text, "cramer") {
        let (nr, nc, t) = table(&r[1])?;
        let mut v = 0.0_f64;
        // SAFETY: as above.
        let code = unsafe { c::rm_stats_cramers_v(t.as_ptr(), nr, nc, &raw mut v, null_mut()) };
        assert_eq!(code, 0);
        assert!(stat_ok(v, r[2].parse()?), "{}", r[1]);
    }
    for r in rows(&text, "phi") {
        let t = counts(&r[1])?;
        let mut v = 0.0_f64;
        // SAFETY: as above.
        let code =
            unsafe { c::rm_stats_phi_coefficient(t[0], t[1], t[2], t[3], &raw mut v, null_mut()) };
        assert_eq!(code, 0);
        assert!(stat_ok(v, r[2].parse()?), "{}", r[1]);
    }
    Ok(())
}

#[test]
fn expected_counts_of_a_table() -> Res {
    let t = [10_u64, 20, 30, 40];
    let mut out = [0.0_f64; 4];
    // SAFETY: valid buffers of the stated lengths.
    let code =
        unsafe { c::rm_stats_expected_counts(t.as_ptr(), 2, 2, out.as_mut_ptr(), 4, null_mut()) };
    assert_eq!(code, 0);
    let want = [12.0, 18.0, 28.0, 42.0];
    assert!(
        out.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12),
        "{out:?}"
    );
    Ok(())
}

#[test]
fn gof_and_mcnemar_match_reference() -> Res {
    let text = file("categorical.tsv")?;
    for (kind, g) in [("gof", false), ("ggof", true)] {
        for r in rows(&text, kind) {
            let p: Vec<&str> = r[1].split(';').collect();
            let par: usize = p[0].parse()?;
            let o = counts(p[1])?;
            let e = p[2]
                .split(',')
                .map(str::parse)
                .collect::<Result<Vec<f64>, _>>()?;
            let mut out = c::RmStatsCategorical::<f64>::default();
            // SAFETY: valid buffers of the stated lengths.
            let code = unsafe {
                let f = if g {
                    c::rm_stats_g_test_gof
                } else {
                    c::rm_stats_chi_square_gof
                };
                f(
                    o.as_ptr(),
                    o.len(),
                    e.as_ptr(),
                    e.len(),
                    par,
                    &raw mut out,
                    null_mut(),
                )
            };
            assert_eq!(code, 0);
            assert!(
                stat_ok(out.statistic, r[2].parse()?) && p_ok(out.p_value, r[4].parse()?),
                "{}",
                r[1]
            );
            assert_eq!(out.df, r[3].parse::<f64>()?);
        }
    }
    for r in rows(&text, "mcnemar") {
        let a = counts(&r[1])?;
        let mut out = c::RmStatsTestResult::<f64>::default();
        // SAFETY: valid output.
        let code = unsafe {
            c::rm_stats_mcnemar(a[0], a[1], i32::try_from(a[2])?, &raw mut out, null_mut())
        };
        assert_eq!(code, 0);
        let tol = if a[0] + a[1] > 1000 { 1e-10 } else { 1e-12 };
        let want: f64 = r[4].parse()?;
        assert!(stat_ok(out.statistic, r[2].parse()?), "{}", r[1]);
        assert!(
            (out.p_value - want).abs() <= tol * want + 1e-300,
            "{}",
            r[1]
        );
    }
    Ok(())
}

#[test]
fn uniform_gof_and_f32_agree() -> Res {
    let o = [10_u64, 20, 30];
    let mut a = c::RmStatsCategorical::<f64>::default();
    let mut b = c::RmStatsCategoricalF32::default();
    // SAFETY: valid buffers.
    let (ca, cb) = unsafe {
        (
            c::rm_stats_chi_square_gof_uniform(o.as_ptr(), 3, &raw mut a, null_mut()),
            c::rm_stats_chi_square_gof_uniform_f32(o.as_ptr(), 3, &raw mut b, null_mut()),
        )
    };
    assert_eq!((ca, cb), (0, 0));
    assert!((a.statistic - 10.0).abs() < 1e-12 && (f64::from(b.statistic) - 10.0).abs() < 1e-5);
    Ok(())
}

fn code_of(name: &str) -> i32 {
    match name {
        "bonferroni" => 0,
        "sidak" => 1,
        "holm" => 2,
        "holm_sidak" => 3,
        "hochberg" => 4,
        "bh" => 5,
        "by" => 6,
        other => panic!("unknown method {other}"),
    }
}

#[test]
fn p_adjust_and_reject_match_reference() -> Res {
    let text = file("p_adjust_cases.tsv")?;
    let mut lists: Vec<Vec<f64>> = Vec::new();
    let mut checked = 0_usize;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f[0] {
            "P" => lists.push(
                f[2].split_whitespace()
                    .map(str::parse)
                    .collect::<Result<_, _>>()?,
            ),
            "R" => {
                let p = &lists[f[1].parse::<usize>()?];
                let (m, alpha, code) = (p.len(), f[3].parse::<f64>()?, code_of(f[2]));
                let want: Vec<u8> = f[4].bytes().map(|b| b - b'0').collect();
                let (mut adj, mut work) = (vec![0.0_f64; m], vec![0_usize; m]);
                // SAFETY: valid buffers of the stated lengths.
                let rc = unsafe {
                    c::rm_stats_p_adjust(
                        p.as_ptr(),
                        m,
                        code,
                        adj.as_mut_ptr(),
                        m,
                        work.as_mut_ptr(),
                        m,
                        null_mut(),
                    )
                };
                assert_eq!(rc, 0);
                let by_adjusted: Vec<u8> = adj.iter().map(|&a| u8::from(a <= alpha)).collect();
                assert_eq!(by_adjusted, want);
                let (mut flags, mut n) = (vec![7_u8; m], 0_usize);
                // SAFETY: valid buffers; the flags start with garbage bytes on purpose.
                let rc = unsafe {
                    c::rm_stats_reject(
                        p.as_ptr(),
                        m,
                        alpha,
                        code,
                        flags.as_mut_ptr(),
                        m,
                        work.as_mut_ptr(),
                        m,
                        &raw mut n,
                        null_mut(),
                    )
                };
                assert_eq!(rc, 0);
                assert_eq!(flags, want);
                assert_eq!(n, want.iter().filter(|&&b| b == 1).count());
                checked += 1;
            }
            "H" => {
                let p = [0.01_f64, 0.04, 0.03, 0.005];
                let (mut out, mut work) = ([0.0_f64; 4], [0_usize; 4]);
                // SAFETY: valid buffers.
                let rc = unsafe {
                    c::rm_stats_p_adjust(
                        p.as_ptr(),
                        4,
                        code_of(&f[1].replace('-', "_")),
                        out.as_mut_ptr(),
                        4,
                        work.as_mut_ptr(),
                        4,
                        null_mut(),
                    )
                };
                assert_eq!(rc, 0);
                for (got, w) in out.iter().zip(f[2].split_whitespace()) {
                    assert!((got - w.parse::<f64>()?).abs() <= 1e-12, "{}", f[1]);
                }
            }
            _ => {}
        }
    }
    assert!(checked > 6000, "{checked}");
    Ok(())
}

#[test]
fn invalid_input_gives_codes_not_crashes() {
    let mut d = c::RmStatsErrorDetail::default();
    let mut out = c::RmStatsCategorical::<f64>::default();
    // A 1 by 1 table is invalid.
    let t = [5_u64];
    // SAFETY: valid buffers.
    let rc = unsafe {
        c::rm_stats_chi_square_independence(t.as_ptr(), 1, 1, 0, &raw mut out, &raw mut d)
    };
    assert_eq!(rc & 0xff, c::RM_STATS_INVALID_INPUT);
    // A p-value above 1 is invalid.
    let p = [0.5_f64, 1.5];
    let (mut o, mut w) = ([0.0_f64; 2], [0_usize; 2]);
    // SAFETY: valid buffers.
    let rc = unsafe {
        c::rm_stats_p_adjust(
            p.as_ptr(),
            2,
            0,
            o.as_mut_ptr(),
            2,
            w.as_mut_ptr(),
            2,
            &raw mut d,
        )
    };
    assert_eq!(rc & 0xff, c::RM_STATS_INVALID_INPUT);
    // An unknown method code is invalid.
    let ok = [0.5_f64, 0.25];
    // SAFETY: valid buffers.
    let rc = unsafe {
        c::rm_stats_p_adjust(
            ok.as_ptr(),
            2,
            99,
            o.as_mut_ptr(),
            2,
            w.as_mut_ptr(),
            2,
            &raw mut d,
        )
    };
    assert_eq!(rc & 0xff, c::RM_STATS_INVALID_INPUT);
    // A null pointer is reported, not followed.
    // SAFETY: the null input is checked before use.
    let rc = unsafe {
        c::rm_stats_p_adjust(
            null(),
            2,
            0,
            o.as_mut_ptr(),
            2,
            w.as_mut_ptr(),
            2,
            &raw mut d,
        )
    };
    assert_eq!(rc & 0xff, c::RM_STATS_NULL_POINTER);
    // McNemar with no discordant pair has no value.
    let mut r = c::RmStatsTestResult::<f64>::default();
    // SAFETY: valid output.
    let rc = unsafe { c::rm_stats_mcnemar(0, 0, 0, &raw mut r, &raw mut d) };
    assert_ne!(rc, 0);
}
