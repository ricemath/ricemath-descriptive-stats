//! Given the oracle rows of `tests/data/ratio.tsv`, when the C exports of the ratio of two sample
//! means replay them, then the kind is equal, the limits agree within the tolerance of the file,
//! a limit that does not exist is NaN and an invalid input gives an error code.
#![cfg(test)]
use core::ptr::null_mut;
use ricemath_descriptive_stats_capi as c;

type Out = c::RmStatsRatio;

fn lines() -> Vec<Vec<String>> {
    let path = format!("{}/../tests/data/ratio.tsv", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

fn list(s: &str) -> Vec<f64> {
    s.split(',').map(|p| p.parse().unwrap()).collect()
}

fn variances(s: &str) -> i32 {
    i32::from(s == "welch")
}

/// Calls the export that belongs to the row; returns the code and the result.
fn replay(f: &[String]) -> (i32, Out) {
    let mut out = Out {
        ratio: 0.0,
        df: 0.0,
        t_quantile: 0.0,
        lower: 0.0,
        upper: 0.0,
        up_to: 0.0,
        from: 0.0,
        kind: -1,
    };
    let conf: f64 = f[4].parse().unwrap();
    let (x, y) = (list(&f[1]), list(&f[2]));
    // SAFETY: the buffers are valid for the stated lengths; the detail is null.
    let code = unsafe {
        match f[0].as_str() {
            "ratio_of_means" => c::rm_stats_ratio_of_means(
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                variances(&f[3]),
                conf,
                &raw mut out,
                null_mut(),
            ),
            "ratio_of_means_paired" => c::rm_stats_ratio_of_means_paired(
                x.as_ptr(),
                x.len(),
                y.as_ptr(),
                y.len(),
                conf,
                &raw mut out,
                null_mut(),
            ),
            _ => c::rm_stats_ratio_of_means_from_summary(
                x[0],
                x[1],
                x[2] as usize,
                y[0],
                y[1],
                y[2] as usize,
                variances(&f[3]),
                conf,
                &raw mut out,
                null_mut(),
            ),
        }
    };
    (code, out)
}

fn near(a: f64, b: f64, scale: f64, tol: f64, what: &str) {
    assert!((a - b).abs() <= tol * scale, "{what}: got {a}, want {b}");
}

#[test]
fn oracle_rows_replay_through_the_c_exports() {
    let mut absent = 0;
    let mut forms = [0_usize; 3];
    for f in lines() {
        let (code, o) = replay(&f);
        assert_eq!(code, 0, "{f:?}");
        forms[usize::from(f[0] != "ratio_of_means")
            + usize::from(f[0] == "ratio_of_means_paired")] += 1;
        let want_ratio: f64 = f[6].parse().unwrap();
        near(o.ratio, want_ratio, want_ratio.abs(), 1e-12, "ratio");
        let (a, b) = match f[5].as_str() {
            "bounded" => {
                assert_eq!(o.kind, c::RM_STATS_RATIO_BOUNDED);
                assert!(o.up_to.is_nan() && o.from.is_nan());
                (o.lower, o.upper)
            }
            "outside" => {
                assert_eq!(o.kind, c::RM_STATS_RATIO_OUTSIDE);
                assert!(o.lower.is_nan() && o.upper.is_nan());
                (o.up_to, o.from)
            }
            _ => {
                assert_eq!(o.kind, c::RM_STATS_RATIO_UNLIMITED, "{f:?}");
                assert!(
                    o.lower.is_nan() && o.upper.is_nan() && o.up_to.is_nan() && o.from.is_nan()
                );
                absent += 1;
                continue;
            }
        };
        let (wa, wb): (f64, f64) = (f[9].parse().unwrap(), f[10].parse().unwrap());
        let scale = wa.abs().max(wb.abs()).max(want_ratio.abs());
        near(a, wa, scale, 1e-9, "first limit");
        near(b, wb, scale, 1e-9, "second limit");
    }
    assert!(
        forms.iter().all(|&n| n > 0),
        "every form is replayed: {forms:?}"
    );
    assert!(absent > 0, "a case without limits is replayed");
}

#[test]
fn raw_and_summary_forms_give_the_same_limits() {
    let rows = lines();
    let mut pairs = 0;
    for w in rows.windows(2) {
        let same = w[0][0] == "ratio_of_means"
            && w[1][0] == "ratio_of_means_from_summary"
            && w[0][3] == w[1][3]
            && w[0][4] == w[1][4]
            && w[0][5] == w[1][5];
        if !same {
            continue;
        }
        let (_, a) = replay(&w[0]);
        let (_, b) = replay(&w[1]);
        assert_eq!(a.kind, b.kind, "{:?}", w[0]);
        let scale = a.ratio.abs().max(a.lower.abs()).max(a.upper.abs());
        let scale = if scale.is_finite() {
            scale
        } else {
            a.ratio.abs()
        };
        for (p, q) in [
            (a.lower, b.lower),
            (a.upper, b.upper),
            (a.up_to, b.up_to),
            (a.from, b.from),
        ] {
            assert_eq!(p.is_nan(), q.is_nan());
            if !p.is_nan() {
                near(p, q, scale.max(p.abs()).max(q.abs()), 1e-7, "limit");
            }
        }
        pairs += 1;
    }
    assert!(pairs > 0, "raw and summary rows pair up");
}

#[test]
fn half_line_kinds_have_one_limit_and_nan() {
    // A constant-free case with the mean of y exactly on the edge is not in the oracle: the
    // kind helper is checked through a bounded row with `sd` 0, which has equal limits.
    let (code, o) = {
        let mut out = Out {
            ratio: 0.0,
            df: 0.0,
            t_quantile: 0.0,
            lower: 0.0,
            upper: 0.0,
            up_to: 0.0,
            from: 0.0,
            kind: -1,
        };
        // SAFETY: the output is valid; the detail is null.
        let code = unsafe {
            c::rm_stats_ratio_of_means_from_summary(
                6.0,
                0.0,
                4,
                3.0,
                0.0,
                4,
                0,
                0.95,
                &raw mut out,
                null_mut(),
            )
        };
        (code, out)
    };
    assert_eq!(code, 0);
    assert_eq!(o.kind, c::RM_STATS_RATIO_BOUNDED);
    assert_eq!((o.lower, o.upper), (2.0, 2.0));
}

#[test]
fn invalid_input_gives_codes_and_leaves_the_output() {
    let mut out = Out {
        ratio: 7.0,
        df: 0.0,
        t_quantile: 0.0,
        lower: 0.0,
        upper: 0.0,
        up_to: 0.0,
        from: 0.0,
        kind: -1,
    };
    let mut d = c::RmStatsErrorDetail::default();
    // SAFETY: the output and the detail are valid.
    let zero = unsafe {
        c::rm_stats_ratio_of_means_from_summary(
            1.0,
            1.0,
            5,
            0.0,
            1.0,
            5,
            0,
            0.95,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(zero & 0xff, c::RM_STATS_NO_VALUE);
    // SAFETY: as above.
    let bad = unsafe {
        c::rm_stats_ratio_of_means_from_summary(
            1.0,
            1.0,
            5,
            2.0,
            1.0,
            5,
            9,
            0.95,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(bad & 0xff, c::RM_STATS_INVALID_INPUT);
    // SAFETY: as above.
    let few = unsafe {
        c::rm_stats_ratio_of_means_from_summary(
            1.0,
            1.0,
            1,
            2.0,
            1.0,
            5,
            0,
            0.95,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(few & 0xff, c::RM_STATS_INVALID_INPUT);
    let x = [1.0_f64, 2.0, 3.0];
    // SAFETY: the null pointer is the case under test; lengths are not read.
    let null = unsafe {
        c::rm_stats_ratio_of_means(
            core::ptr::null(),
            3,
            x.as_ptr(),
            3,
            0,
            0.95,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(null & 0xff, c::RM_STATS_NULL_POINTER);
    // SAFETY: the buffers are valid.
    let len = unsafe {
        c::rm_stats_ratio_of_means_paired(
            x.as_ptr(),
            3,
            x.as_ptr(),
            2,
            0.95,
            &raw mut out,
            null_mut(),
        )
    };
    assert_eq!(len & 0xff, c::RM_STATS_INVALID_INPUT);
    assert_eq!(out.ratio, 7.0);
}
