//! Given the oracle rows of `tests/data/ratio.tsv`, when the C exports of the ratio of two sample
//! means replay them, then the kind is equal, the limits agree within the tolerance of the file,
//! a limit that does not exist is NaN and an invalid input gives an error code.
#![cfg(test)]
use core::ptr::{null, null_mut};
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

fn count(s: &str) -> usize {
    s.split(',').nth(2).unwrap().parse().unwrap()
}

fn variances(s: &str) -> i32 {
    i32::from(s == "welch")
}

fn blank() -> Out {
    Out {
        ratio: 0.0,
        df: 0.0,
        t_quantile: 0.0,
        lower: 0.0,
        upper: 0.0,
        up_to: 0.0,
        from: 0.0,
        kind: -1,
    }
}

fn raw(f: &[String], out: &mut Out) -> i32 {
    let (x, y) = (list(&f[1]), list(&f[2]));
    let conf: f64 = f[4].parse().unwrap();
    // SAFETY: the buffers are valid for the stated lengths; the detail is null.
    unsafe {
        c::rm_stats_ratio_of_means(
            x.as_ptr(),
            x.len(),
            y.as_ptr(),
            y.len(),
            variances(&f[3]),
            conf,
            out,
            null_mut(),
        )
    }
}

fn paired(f: &[String], out: &mut Out) -> i32 {
    let (x, y) = (list(&f[1]), list(&f[2]));
    let conf: f64 = f[4].parse().unwrap();
    // SAFETY: the buffers are valid for the stated lengths; the detail is null.
    unsafe {
        c::rm_stats_ratio_of_means_paired(
            x.as_ptr(),
            x.len(),
            y.as_ptr(),
            y.len(),
            conf,
            out,
            null_mut(),
        )
    }
}

fn summary(m1: (f64, f64, usize), m2: (f64, f64, usize), v: i32, out: &mut Out) -> i32 {
    // SAFETY: the output is valid; the detail is null.
    unsafe {
        c::rm_stats_ratio_of_means_from_summary(
            m1.0,
            m1.1,
            m1.2,
            m2.0,
            m2.1,
            m2.2,
            v,
            0.95,
            out,
            null_mut(),
        )
    }
}

/// Calls the export that belongs to the row; returns the code and the result.
fn replay(f: &[String]) -> (i32, Out) {
    let mut out = blank();
    let code = match f[0].as_str() {
        "ratio_of_means" => raw(f, &mut out),
        "ratio_of_means_paired" => paired(f, &mut out),
        _ => {
            let (a, b) = (list(&f[1]), list(&f[2]));
            let conf: f64 = f[4].parse().unwrap();
            // SAFETY: the output is valid; the detail is null.
            unsafe {
                c::rm_stats_ratio_of_means_from_summary(
                    a[0],
                    a[1],
                    count(&f[1]),
                    b[0],
                    b[1],
                    count(&f[2]),
                    variances(&f[3]),
                    conf,
                    &raw mut out,
                    null_mut(),
                )
            }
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
                assert!(o.lower.is_nan() && o.upper.is_nan());
                assert!(o.up_to.is_nan() && o.from.is_nan());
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
            && w[0][3..6] == w[1][3..6];
        if !same {
            continue;
        }
        let (_, a) = replay(&w[0]);
        let (_, b) = replay(&w[1]);
        assert_eq!(a.kind, b.kind, "{:?}", w[0]);
        for (p, q) in [
            (a.lower, b.lower),
            (a.upper, b.upper),
            (a.up_to, b.up_to),
            (a.from, b.from),
        ] {
            assert_eq!(p.is_nan(), q.is_nan());
            if !p.is_nan() {
                near(p, q, 1.0 + p.abs().max(q.abs()), 1e-7, "limit");
            }
        }
        pairs += 1;
    }
    assert!(pairs > 0, "raw and summary rows pair up");
}

#[test]
fn constant_samples_give_equal_limits() {
    let mut out = blank();
    assert_eq!(summary((6.0, 0.0, 4), (3.0, 0.0, 4), 0, &mut out), 0);
    assert_eq!(out.kind, c::RM_STATS_RATIO_BOUNDED);
    assert_eq!((out.lower, out.upper), (2.0, 2.0));
}

#[test]
fn zero_mean_has_no_value_and_leaves_the_output() {
    let mut out = blank();
    out.ratio = 7.0;
    let code = summary((1.0, 1.0, 5), (0.0, 1.0, 5), 0, &mut out);
    assert_eq!(code & 0xff, c::RM_STATS_NO_VALUE);
    assert!((out.ratio - 7.0).abs() < f64::EPSILON);
}

#[test]
fn invalid_codes_and_counts_are_refused() {
    let mut out = blank();
    let bad = summary((1.0, 1.0, 5), (2.0, 1.0, 5), 9, &mut out);
    assert_eq!(bad & 0xff, c::RM_STATS_INVALID_INPUT);
    let few = summary((1.0, 1.0, 1), (2.0, 1.0, 5), 0, &mut out);
    assert_eq!(few & 0xff, c::RM_STATS_INVALID_INPUT);
}

#[test]
fn null_pointer_and_unequal_lengths_are_refused() {
    let mut out = blank();
    let x = [1.0_f64, 2.0, 3.0];
    // SAFETY: the null pointer is the case under test; the other buffers are valid.
    let code = unsafe {
        c::rm_stats_ratio_of_means(null(), 3, x.as_ptr(), 3, 0, 0.95, &raw mut out, null_mut())
    };
    assert_eq!(code & 0xff, c::RM_STATS_NULL_POINTER);
    // SAFETY: the buffers are valid for the stated lengths.
    let code = unsafe {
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
    assert_eq!(code & 0xff, c::RM_STATS_INVALID_INPUT);
}
