//! The C exports of the running statistics replay the reference files and refuse bad input.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_descriptive_stats_capi as c;

fn list(text: &str) -> Vec<f64> {
    text.split(',')
        .map(|v| v.parse().unwrap_or(f64::NAN))
        .collect()
}
fn f(text: &str) -> f64 {
    text.parse().unwrap_or(f64::NAN)
}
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
const FILE: &str = "../tests/data/streaming.tsv";
const FILE32: &str = "../tests/data/streaming_f32.tsv";

/// One FFI call; every pointer argument is a live local or a null the test checks.
macro_rules! ffi {
    ($call:expr) => {
        // SAFETY: the arguments are valid locals, slices or the null a test checks.
        unsafe { $call }
    };
}

/// A count as `f64`; counts here are far below 2^32, so the value is exact.
fn num(v: u64) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}
fn unum(v: usize) -> f64 {
    num(u64::try_from(v).unwrap_or(u64::MAX))
}
/// Round to `f32` like an `as` cast.
#[expect(
    clippy::cast_possible_truncation,
    reason = "stays: no std f64-to-f32 conversion; the file values must round once like `as`"
)]
fn to_f32(v: f64) -> f32 {
    v as f32
}

fn get(
    call: unsafe extern "C" fn(
        *const c::RmStatsMoments,
        *mut f64,
        *mut c::RmStatsErrorDetail,
    ) -> i32,
    s: &c::RmStatsMoments,
) -> f64 {
    let mut out = f64::NAN;
    // SAFETY: valid state, output and null detail.
    assert_eq!(unsafe { call(s, &raw mut out, null_mut()) }, 0);
    out
}

#[test]
fn moments_replay_with_push_array_and_merge() {
    for row in &rows(FILE, "moments") {
        let xs = list(&row[2]);
        let (n, mean, m2) = (f(&row[3]), f(&row[4]), f(&row[5]));
        let big = xs[0].abs() > 1e8;
        let mut s = c::RmStatsMoments::default();
        let mut p = c::RmStatsMoments::default();
        assert_eq!(
            ffi!(c::rm_stats_running_moments_init(&raw mut s, null_mut())),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_moments_init(&raw mut p, null_mut())),
            0
        );
        for &x in &xs {
            assert_eq!(
                ffi!(c::rm_stats_running_moments_push(&raw mut s, x, null_mut())),
                0
            );
        }
        let k = xs.len() / 2;
        let mut a = c::RmStatsMoments::default();
        ffi!(c::rm_stats_running_moments_init(&raw mut a, null_mut()));
        assert_eq!(
            ffi!(c::rm_stats_running_moments_push_array(
                &raw mut a,
                xs.as_ptr(),
                k,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_moments_push_array(
                &raw mut p,
                xs[k..].as_ptr(),
                xs.len() - k,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_moments_merge(
                &raw mut a,
                &raw const p,
                null_mut()
            )),
            0
        );
        for (st, tol) in [(&s, 1e-12), (&a, 1e-13)] {
            let mut cnt = 0u64;
            assert_eq!(
                ffi!(c::rm_stats_running_moments_count(
                    st,
                    &raw mut cnt,
                    null_mut()
                )),
                0
            );
            assert_eq!(num(cnt), n, "{}", row[1]);
            assert!(
                close(get(c::rm_stats_running_moments_mean, st), mean, tol, 0.0),
                "mean {}",
                row[1]
            );
            assert!(
                close(
                    get(c::rm_stats_running_moments_variance_population, st),
                    m2 / n,
                    tol,
                    0.0
                ),
                "varp {}",
                row[1]
            );
            if n >= 2.0 {
                assert!(close(
                    get(c::rm_stats_running_moments_variance, st),
                    m2 / (n - 1.0),
                    tol,
                    0.0
                ));
            }
            assert_eq!(get(c::rm_stats_running_moments_min, st), f(&row[8]));
            assert_eq!(get(c::rm_stats_running_moments_max, st), f(&row[9]));
            if m2 > 0.0 {
                let (m3, m4) = (f(&row[6]), f(&row[7]));
                let (a2, b2, c2) = (m2 / n, m3 / n, m4 / n);
                let tr = if big { 1e-9 } else { 1e-12 };
                let mut out = 0.0;
                assert_eq!(
                    ffi!(c::rm_stats_running_moments_skewness(
                        st,
                        0,
                        &raw mut out,
                        null_mut()
                    )),
                    0
                );
                assert!(
                    close(out, b2 / (a2 * a2.sqrt()), tr, 1.0),
                    "skew {}",
                    row[1]
                );
                assert_eq!(
                    ffi!(c::rm_stats_running_moments_kurtosis(
                        st,
                        0,
                        &raw mut out,
                        null_mut()
                    )),
                    0
                );
                assert!(close(out, c2 / a2 / a2 - 3.0, tr, 1.0), "kurt {}", row[1]);
            }
        }
    }
}

#[test]
fn weighted_replay() {
    for row in &rows(FILE, "weighted") {
        let (xs, ws) = (list(&row[2]), list(&row[3]));
        let (sw, mean, m2) = (f(&row[4]), f(&row[5]), f(&row[6]));
        let mut s = c::RmStatsWeighted::default();
        let (mut sum, mut m, mut v) = (0.0, 0.0, 0.0);
        ffi!(c::rm_stats_running_weighted_init(&raw mut s, null_mut()));
        assert_eq!(
            ffi!(c::rm_stats_running_weighted_push_array(
                &raw mut s,
                xs.as_ptr(),
                xs.len(),
                ws.as_ptr(),
                ws.len(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_weighted_sum_of_weights(
                &raw const s,
                &raw mut sum,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_weighted_mean(
                &raw const s,
                &raw mut m,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_weighted_variance(
                &raw const s,
                &raw mut v,
                null_mut()
            )),
            0
        );
        let mut x2 = c::RmStatsWeighted::default();
        ffi!(c::rm_stats_running_weighted_init(&raw mut x2, null_mut()));
        assert_eq!(
            ffi!(c::rm_stats_running_weighted_push(
                &raw mut x2,
                xs[0],
                ws[0],
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_weighted_merge(
                &raw mut x2,
                &x2.clone(),
                null_mut()
            )),
            0
        );
        assert!(close(sum, sw, 1e-13, 0.0));
        assert!(close(m, mean, 1e-13, 0.0), "mean {}", row[1]);
        assert!(close(v, m2 / sw, 1e-12, 0.0), "var {}", row[1]);
    }
}

#[test]
fn covariance_replay() {
    for row in &rows(FILE, "cov") {
        let (xs, ys) = (list(&row[2]), list(&row[3]));
        let (mx, my, sxx, syy, sxy) = (f(&row[4]), f(&row[5]), f(&row[6]), f(&row[7]), f(&row[8]));
        let n = unum(xs.len());
        let mut s = c::RmStatsCovariance::default();
        let (mut cov, mut cor, mut slope, mut icpt) = (0.0, 0.0, 0.0, 0.0);
        ffi!(c::rm_stats_running_covariance_init(&raw mut s, null_mut()));
        assert_eq!(
            ffi!(c::rm_stats_running_covariance_push_array(
                &raw mut s,
                xs.as_ptr(),
                xs.len(),
                ys.as_ptr(),
                ys.len(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_covariance_covariance(
                &raw const s,
                &raw mut cov,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_covariance_correlation(
                &raw const s,
                &raw mut cor,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_covariance_slope(
                &raw const s,
                &raw mut slope,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_covariance_intercept(
                &raw const s,
                &raw mut icpt,
                null_mut()
            )),
            0
        );
        let _ = (mx, syy);
        assert!(close(cov, sxy / (n - 1.0), 1e-12, 1.0), "cov {}", row[1]);
        assert!(close(slope, sxy / sxx, 1e-12, 1.0), "slope {}", row[1]);
        assert!(
            close(icpt, my - sxy / sxx * mx, 1e-9, 1.0),
            "icpt {}",
            row[1]
        );
        assert!(
            close(cor, sxy / (sxx * syy).sqrt(), 1e-12, 1.0),
            "cor {}",
            row[1]
        );
    }
}

#[test]
fn exponential_replay() {
    for row in &rows(FILE, "ewm") {
        let (alpha, xs) = (f(&row[2]), list(&row[3]));
        let mut s = c::RmStatsExponential::default();
        let (mut m, mut v) = (0.0, 0.0);
        assert_eq!(
            ffi!(c::rm_stats_exponential_moments_init(
                &raw mut s,
                alpha,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_exponential_moments_push_array(
                &raw mut s,
                xs.as_ptr(),
                xs.len(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_exponential_moments_mean(
                &raw const s,
                &raw mut m,
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_exponential_moments_variance(
                &raw const s,
                &raw mut v,
                null_mut()
            )),
            0
        );
        assert!(close(m, f(&row[4]), 1e-13, 1.0), "mean {}", row[1]);
        assert!(
            (v - f(&row[5])).abs() <= 1e-12 * f(&row[5]).max(1e-3),
            "var {}",
            row[1]
        );
    }
}

#[test]
fn float_moments_replay() {
    for row in &rows(FILE32, "moments") {
        let xs: Vec<f32> = list(&row[2]).iter().map(|&v| to_f32(v)).collect();
        let mut s = c::RmStatsMomentsF32::default();
        let mut m = 0.0f32;
        ffi!(c::rm_stats_running_moments_init_f32(&raw mut s, null_mut()));
        assert_eq!(
            ffi!(c::rm_stats_running_moments_push_array_f32(
                &raw mut s,
                xs.as_ptr(),
                xs.len(),
                null_mut()
            )),
            0
        );
        assert_eq!(
            ffi!(c::rm_stats_running_moments_mean_f32(
                &raw const s,
                &raw mut m,
                null_mut()
            )),
            0
        );
        assert!(
            close(f64::from(m), f(&row[4]), 1e-4, 1.0),
            "mean {}",
            row[1]
        );
    }
}

#[test]
fn invalid_input_gives_codes_and_detail() {
    let mut s = c::RmStatsMoments::default();
    let mut d = c::RmStatsErrorDetail::default();
    let mut out = 0.0;
    ffi!(c::rm_stats_running_moments_init(&raw mut s, null_mut()));
    let code = ffi!(c::rm_stats_running_moments_push(
        &raw mut s,
        f64::NAN,
        &raw mut d
    ));
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_INVALID_INPUT);
    assert_eq!(d.code, code);
    let code = ffi!(c::rm_stats_running_moments_mean(
        &raw const s,
        &raw mut out,
        &raw mut d
    ));
    assert_eq!(
        c::rm_stats_error_kind(code),
        c::RM_STATS_INVALID_INPUT,
        "empty state"
    );
    let code = ffi!(c::rm_stats_running_moments_push(
        null_mut(),
        1.0,
        &raw mut d
    ));
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_NULL_POINTER);
    let code = ffi!(c::rm_stats_running_moments_merge(
        &raw mut s,
        null(),
        &raw mut d
    ));
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_NULL_POINTER);
    let mut e = c::RmStatsExponential::default();
    let code = ffi!(c::rm_stats_exponential_moments_init(
        &raw mut e, 0.0, &raw mut d
    ));
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_INVALID_INPUT);
    let code = ffi!(c::rm_stats_running_moments_skewness(
        &raw const s,
        7,
        &raw mut out,
        &raw mut d
    ));
    assert_eq!(c::rm_stats_error_kind(code), c::RM_STATS_INVALID_INPUT);
}
