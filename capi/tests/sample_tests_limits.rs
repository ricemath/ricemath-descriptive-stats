//! Given the C exports of the two-sample tests and the limit functions, when they run on the
//! reference rows of `tests/fixtures/`, then they agree with the rows and an invalid input
//! gives an error code and detail.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_descriptive_stats_capi as c;

type Row = Vec<String>;

fn rows(file: &str, kind: &str) -> Vec<Row> {
    let path = format!("{}/../tests/fixtures/{file}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|r| r.first().map(String::as_str) == Some(kind))
        .collect()
}

fn field(rs: &[Row], case: &str, name: &str) -> f64 {
    rs.iter().find(|r| r[1] == case && r[5] == name).unwrap()[6]
        .parse()
        .unwrap()
}

fn data(s: &str) -> (Vec<f64>, Vec<u8>) {
    s.split(',')
        .map(|p| {
            let (v, f) = p.split_once(':').unwrap();
            (v.parse::<f64>().unwrap(), u8::from(f == "1"))
        })
        .unzip()
}

fn cens(s: &str) -> i32 {
    i32::from(s.starts_with("left"))
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
}

fn frac(s: &str) -> f64 {
    let (a, b) = s.split_once('/').unwrap();
    a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap()
}

#[test]
fn exact_and_limit_law_tails_match_the_reference_rows() {
    for r in rows("ecdf_tests.tsv", "ks_volume") {
        let n: usize = r[1].parse().unwrap();
        let want: f64 = r[3].parse().unwrap();
        let mut scratch = vec![0.0; c::rm_stats_ks_one_sample_work_len(n)];
        let mut out = 0.0;
        // SAFETY: the buffers are valid for the stated lengths.
        let code = unsafe {
            c::rm_stats_kolmogorov_exact_sf(
                n,
                frac(&r[2]),
                scratch.as_mut_ptr(),
                scratch.len(),
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(code, 0);
        assert!((1.0 - out - want).abs() < 1e-12);
    }
    for r in rows("ecdf_tests.tsv", "ad_sf") {
        let (copies, x, want): (usize, f64, f64) = (
            r[1].parse().unwrap(),
            r[2].parse().unwrap(),
            r[3].parse().unwrap(),
        );
        let (mut a, mut b) = (0.0, 0.0);
        let codes = (
            // SAFETY: the output is valid.
            unsafe { c::rm_stats_anderson_darling_sf(x, copies, &raw mut a, null_mut()) },
            // SAFETY: the output is valid.
            unsafe { c::rm_stats_anderson_darling_sf_at(x, copies, 0.5, &raw mut b, null_mut()) },
        );
        assert_eq!(codes, (0, 0));
        assert!((a - want).abs() < 1e-8 && (b - want).abs() < 1e-8);
    }
}

#[test]
fn the_ecdf_tests_agree_with_the_crate_and_reject_bad_input() {
    use ricemath_descriptive_stats::{Method, ecdf_tests as ec};
    let (x, y) = ([1.0_f64, 2.0, 2.5], [3.0, 4.0, 0.5, 2.2]);
    let mut out = c::RmStatsTestResult::default();
    let mut s = [0.0; 16];
    // SAFETY: the buffers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_ks_two_sample(
            x.as_ptr(),
            3,
            y.as_ptr(),
            4,
            1,
            s.as_mut_ptr(),
            16,
            &raw mut out,
            null_mut(),
        )
    };
    let want = ec::ks_two_sample(&x, &y, Method::Asymptotic, &mut s).unwrap();
    assert_eq!(
        (code, out.statistic, out.p_value),
        (0, want.statistic, want.p_value)
    );
    // SAFETY: the buffers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_kuiper_two_sample(
            x.as_ptr(),
            3,
            y.as_ptr(),
            4,
            s.as_mut_ptr(),
            16,
            &raw mut out,
            null_mut(),
        )
    };
    let want = ec::kuiper_two_sample(&x, &y, &mut s).unwrap();
    assert_eq!((code, out.statistic), (0, want.statistic));
    let mut cdf = [0.1, 0.4, 0.8, 0.95];
    // SAFETY: the buffers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_anderson_darling_one_sample(cdf.as_mut_ptr(), 4, &raw mut out, null_mut())
    };
    let want = ec::anderson_darling_one_sample(&mut [0.1, 0.4, 0.8, 0.95]).unwrap();
    assert_eq!((code, out.p_value), (0, want.p_value));
    let (data, sizes) = ([1.0, 2.0, 3.5, 4.0, 5.0, 0.2, 6.0], [3_usize, 4]);
    let mut k = c::RmStatsAdK::default();
    let mut s2 = [0.0; 14];
    // SAFETY: the buffers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_anderson_darling_k_sample(
            data.as_ptr(),
            7,
            sizes.as_ptr(),
            2,
            s2.as_mut_ptr(),
            14,
            &raw mut k,
            null_mut(),
        )
    };
    let want = ec::anderson_darling_k_sample(&data, &sizes, &mut s2).unwrap();
    assert_eq!((code, k.statistic, k.mean), (0, want.statistic, want.mean));
}

#[test]
fn the_ecdf_tests_reject_bad_input() {
    let (x, y) = ([1.0_f64, 2.0, 2.5], [3.0, 4.0, 0.5, 2.2]);
    let mut out = c::RmStatsTestResult::default();
    let mut s = [0.0; 16];
    // An invalid method code names the argument.
    let mut d = c::RmStatsErrorDetail::default();
    // SAFETY: the buffers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_ks_two_sample(
            x.as_ptr(),
            3,
            y.as_ptr(),
            4,
            9,
            s.as_mut_ptr(),
            16,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(code & 0xff, c::RM_STATS_INVALID_INPUT);
    assert_eq!(d.code, code);
    // A null pointer is refused before the call.
    // SAFETY: a null required pointer is the case under test.
    let code = unsafe {
        c::rm_stats_kuiper_two_sample(
            null(),
            3,
            y.as_ptr(),
            4,
            s.as_mut_ptr(),
            16,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(code & 0xff, c::RM_STATS_NULL_POINTER);
    // SAFETY: the output is valid.
    let code = unsafe { c::rm_stats_kolmogorov_sf(-1.0, &raw mut s[0], null_mut()) };
    assert_eq!(code & 0xff, c::RM_STATS_INVALID_INPUT);
}

#[test]
fn product_limit_exports_match_the_reference_rows() {
    let rs = rows("censored.tsv", "km");
    let mut seen: Vec<String> = Vec::new();
    for r in &rs {
        if seen.contains(&r[1]) {
            continue;
        }
        seen.push(r[1].clone());
        let case = r[1].as_str();
        let (v, d) = data(&r[3]);
        let (n, cn) = (v.len(), cens(&r[2]));
        let (mut o, mut ov, mut of, mut ova) =
            (vec![0usize; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        let mut km = c::RmStatsKaplanMeier::default();
        // SAFETY: the buffers are valid for the stated lengths.
        let code = unsafe {
            c::rm_stats_kaplan_meier(
                v.as_ptr(),
                n,
                d.as_ptr(),
                cn,
                o.as_mut_ptr(),
                n,
                ov.as_mut_ptr(),
                of.as_mut_ptr(),
                ova.as_mut_ptr(),
                n,
                &raw mut km,
                null_mut(),
            )
        };
        assert_eq!(code, 0, "{case}");
        for j in 0..km.steps {
            close(ov[j], field(&rs, case, &format!("value[{j}]")), 0.0);
            close(of[j], field(&rs, case, &format!("cdf[{j}]")), 1e-13);
            close(ova[j], field(&rs, case, &format!("var[{j}]")), 1e-13);
        }
        close(km.below_first, field(&rs, case, "below"), 1e-13);
        close(
            km.below_first_variance,
            field(&rs, case, "below_var"),
            1e-13,
        );
        let mut m = c::RmStatsKaplanMeierMean::default();
        // SAFETY: the buffers are valid for the stated lengths.
        let code = unsafe {
            c::rm_stats_kaplan_meier_mean(
                v.as_ptr(),
                n,
                d.as_ptr(),
                cn,
                o.as_mut_ptr(),
                n,
                &raw mut m,
                null_mut(),
            )
        };
        assert_eq!(code, 0);
        close(m.mean, field(&rs, case, "mean"), 1e-13);
        close(m.variance, field(&rs, case, "mean_var"), 1e-13);
        assert_eq!(f64::from(m.restricted), field(&rs, case, "restricted"));
        // The estimate at the first step is its own value.
        let mut at = 0.0;
        // SAFETY: the buffers are valid for the stated lengths.
        let code = unsafe {
            c::rm_stats_kaplan_meier_at(
                ov[0],
                ov.as_ptr(),
                of.as_ptr(),
                km.steps,
                km.below_first,
                &raw mut at,
                null_mut(),
            )
        };
        assert_eq!((code, at), (0, of[0]));
    }
}

#[test]
fn interval_exports_match_the_reference_rows() {
    for r in rows("censored.tsv", "iv") {
        let (cn, level) = r[2].split_once('|').unwrap();
        let mut i = c::RmStatsInterval::default();
        // SAFETY: the output is valid.
        let code = unsafe {
            c::rm_stats_kaplan_meier_interval(
                r[3].parse().unwrap(),
                r[4].parse().unwrap(),
                cens(cn),
                level.parse().unwrap(),
                &raw mut i,
                null_mut(),
            )
        };
        assert_eq!(code, 0);
        close(
            if r[5] == "low" { i.lower } else { i.upper },
            r[6].parse().unwrap(),
            1e-12,
        );
    }
}

#[test]
fn two_sample_limit_exports_match_the_reference_rows() {
    let rs = rows("censored.tsv", "lr");
    for r in rs.iter().filter(|r| r[5] == "score") {
        let (x, xd) = data(&r[3]);
        let (y, yd) = data(&r[4]);
        let name = |f: &str| {
            rs.iter()
                .find(|q| q[1] == r[1] && q[2] == r[2] && q[5] == f)
                .unwrap()[6]
                .parse::<f64>()
                .unwrap()
        };
        let mut o = vec![0usize; x.len() + y.len()];
        let mut out = c::RmStatsLogrank::default();
        let w = i32::from(r[2].ends_with("gehan"));
        // SAFETY: the buffers are valid for the stated lengths.
        let code = unsafe {
            c::rm_stats_logrank_test(
                x.as_ptr(),
                x.len(),
                xd.as_ptr(),
                y.as_ptr(),
                y.len(),
                yd.as_ptr(),
                cens(&r[2]),
                w,
                0,
                o.as_mut_ptr(),
                o.len(),
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(code, 0);
        close(out.score, name("score"), 1e-13);
        close(out.variance, name("variance"), 1e-13);
        close(out.statistic, name("statistic"), 1e-13);
        close(out.p_value, name("p_two"), 1e-12);
        // A flag byte other than 0 and 1 is an invalid input, named by its argument.
        let mut bad = xd.clone();
        bad[0] = 2;
        let mut d = c::RmStatsErrorDetail::default();
        // SAFETY: the buffers are valid for the stated lengths.
        let code = unsafe {
            c::rm_stats_logrank_test(
                x.as_ptr(),
                x.len(),
                bad.as_ptr(),
                y.as_ptr(),
                y.len(),
                yd.as_ptr(),
                0,
                0,
                0,
                o.as_mut_ptr(),
                o.len(),
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(code & 0xff, c::RM_STATS_INVALID_INPUT);
        assert_eq!(
            d.field[..10]
                .iter()
                .map(|&b| char::from(b.to_ne_bytes()[0]))
                .collect::<String>(),
            "x_detected"
        );
    }
}

#[test]
fn generalized_kendall_exports_match_the_reference_rows() {
    let rs = rows("censored.tsv", "gk");
    for r in rs.iter().filter(|r| r[5] == "score") {
        let (x, xd) = data(&r[3]);
        let (y, yd) = data(&r[4]);
        let (xc, yc) = r[2].split_once('|').unwrap();
        let mut out = c::RmStatsCensoredKendall::default();
        // SAFETY: the buffers are valid for the stated lengths.
        let code = unsafe {
            c::rm_stats_generalized_kendall(
                x.as_ptr(),
                x.len(),
                xd.as_ptr(),
                cens(xc),
                y.as_ptr(),
                y.len(),
                yd.as_ptr(),
                cens(yc),
                0,
                &raw mut out,
                null_mut(),
            )
        };
        assert_eq!(code, 0);
        close(out.score, field(&rs, &r[1], "score"), 1e-13);
        close(out.variance, field(&rs, &r[1], "variance"), 1e-13);
        close(out.tau, field(&rs, &r[1], "tau"), 1e-13);
        close(out.p_value, field(&rs, &r[1], "p_two"), 1e-12);
    }
}
