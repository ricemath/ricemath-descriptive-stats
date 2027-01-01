//! Given the `_ratio` and `_i64` forms of the C functions, when they get whole numbers, ratios,
//! 2^53 + 1 or a denominator of 0, then they match the plain function, or give an error code.
#![cfg(test)]
use core::ptr::null_mut;
use ricemath_descriptive_stats_capi as c;

/// One call of a C function; the outputs and tables of these tests are valid or null on purpose.
macro_rules! go {
    ($call:expr) => {
        // SAFETY: the outputs and tables of these tests are valid and distinct, or null on purpose.
        unsafe { $call }
    };
}

const BIG: i64 = (1 << 53) + 1;
const TABLE: [u64; 4] = [10, 3, 4, 12];
type Tt = c::RmStatsTTestResult<f64>;
type Iv = c::RmStatsInterval<f64>;

fn ratio(num: i64, den: i64) -> c::RmRatio {
    c::RmRatio { num, den }
}

fn kind(code: i32) -> i32 {
    c::rm_stats_error_kind(code)
}

fn real(call: impl FnOnce(*mut f64) -> i32) -> (i32, f64) {
    let mut out = 0.0;
    (call(&raw mut out), out)
}

fn ttest(call: impl FnOnce(*mut Tt) -> i32) -> (i32, Tt) {
    let mut out = Tt::default();
    (call(&raw mut out), out)
}

fn interval(call: impl FnOnce(*mut Iv) -> i32) -> (i32, Iv) {
    let mut out = Iv::default();
    (call(&raw mut out), out)
}

#[test]
fn the_limit_law_forms_match_the_plain_function() {
    let kol = real(|o| go!(c::rm_stats_kolmogorov_sf(1.0, o, null_mut())));
    assert_eq!(
        real(|o| go!(c::rm_stats_kolmogorov_sf_ratio(ratio(2, 2), o, null_mut()))),
        kol
    );
    assert_eq!(
        real(|o| go!(c::rm_stats_kolmogorov_sf_i64(1, o, null_mut()))),
        kol
    );
    let kui = real(|o| go!(c::rm_stats_kuiper_sf(2.0, o, null_mut())));
    assert_eq!(
        real(|o| go!(c::rm_stats_kuiper_sf_ratio(ratio(6, 3), o, null_mut()))),
        kui
    );
    assert_eq!(
        real(|o| go!(c::rm_stats_kuiper_sf_i64(2, o, null_mut()))),
        kui
    );
    let ad = real(|o| go!(c::rm_stats_anderson_darling_sf(2.0, 1, o, null_mut())));
    assert_eq!(
        real(|o| go!(c::rm_stats_anderson_darling_sf_ratio(
            ratio(4, 2),
            1,
            o,
            null_mut()
        ))),
        ad
    );
    assert_eq!(
        real(|o| go!(c::rm_stats_anderson_darling_sf_i64(2, 1, o, null_mut()))),
        ad
    );
    let at = real(|o| {
        go!(c::rm_stats_anderson_darling_sf_at(
            2.0,
            1,
            0.5,
            o,
            null_mut()
        ))
    });
    let form = real(|o| {
        go!(c::rm_stats_anderson_darling_sf_at_ratio(
            ratio(2, 1),
            1,
            ratio(1, 2),
            o,
            null_mut()
        ))
    });
    assert_eq!(form, at);
    let whole = real(|o| {
        go!(c::rm_stats_anderson_darling_sf_at_i64(
            2,
            1,
            1,
            o,
            null_mut()
        ))
    });
    // A confidence of 1 is not a valid fraction: the only error is about that number.
    assert!(whole.0 == 0 || kind(whole.0) == 1);
}

#[test]
fn the_t_test_forms_match_the_plain_function() {
    let one = ttest(|o| {
        go!(c::rm_stats_t_test_one_sample_from_summary(
            5.0,
            2.0,
            9,
            4.0,
            0.5,
            o,
            null_mut()
        ))
    });
    let form = ttest(|o| {
        let (m, s, u, p) = (ratio(10, 2), ratio(4, 2), ratio(8, 2), ratio(1, 2));
        go!(c::rm_stats_t_test_one_sample_from_summary_ratio(
            m,
            s,
            9,
            u,
            p,
            o,
            null_mut()
        ))
    });
    assert_eq!(form, one);
    let whole = ttest(|o| {
        go!(c::rm_stats_t_test_one_sample_from_summary_i64(
            5,
            2,
            9,
            4,
            1,
            o,
            null_mut()
        ))
    });
    assert!(
        whole.0 == 0 || kind(whole.0) == 1,
        "a confidence of 1 may be refused"
    );
}

#[test]
fn the_two_sample_t_test_forms_match_the_plain_function() {
    let two = ttest(|o| {
        go!(c::rm_stats_t_test_two_sample_from_summary(
            5.0,
            2.0,
            9,
            4.0,
            3.0,
            8,
            1,
            0.5,
            o,
            null_mut()
        ))
    });
    let form = ttest(|o| {
        let (a, b, c2, d, p) = (
            ratio(5, 1),
            ratio(2, 1),
            ratio(4, 1),
            ratio(3, 1),
            ratio(1, 2),
        );
        go!(c::rm_stats_t_test_two_sample_from_summary_ratio(
            a,
            b,
            9,
            c2,
            d,
            8,
            1,
            p,
            o,
            null_mut()
        ))
    });
    assert_eq!(form, two);
    let whole = ttest(|o| {
        go!(c::rm_stats_t_test_two_sample_from_summary_i64(
            5,
            2,
            9,
            4,
            3,
            8,
            1,
            1,
            o,
            null_mut()
        ))
    });
    assert!(
        whole.0 == 0 || kind(whole.0) == 1,
        "a confidence of 1 may be refused"
    );
}

#[test]
fn the_interval_forms_match_the_plain_function() {
    let fisher = interval(|o| {
        go!(c::rm_stats_fisher_odds_ratio_interval(
            TABLE.as_ptr(),
            0.5,
            0,
            o,
            null_mut()
        ))
    });
    let form = interval(|o| {
        go!(c::rm_stats_fisher_odds_ratio_interval_ratio(
            TABLE.as_ptr(),
            ratio(1, 2),
            0,
            o,
            null_mut()
        ))
    });
    assert_eq!(form, fisher);
    let whole = interval(|o| {
        go!(c::rm_stats_fisher_odds_ratio_interval_i64(
            TABLE.as_ptr(),
            1,
            0,
            o,
            null_mut()
        ))
    });
    assert!(whole.0 == 0 || kind(whole.0) == 1);
    let km = interval(|o| {
        go!(c::rm_stats_kaplan_meier_interval(
            0.5,
            0.01,
            0,
            0.5,
            o,
            null_mut()
        ))
    });
    let form = interval(|o| {
        let (cdf, var, level) = (ratio(1, 2), ratio(1, 100), ratio(1, 2));
        go!(c::rm_stats_kaplan_meier_interval_ratio(
            cdf,
            var,
            0,
            level,
            o,
            null_mut()
        ))
    });
    assert_eq!(form, km);
    let whole = interval(|o| {
        go!(c::rm_stats_kaplan_meier_interval_i64(
            1,
            0,
            0,
            1,
            o,
            null_mut()
        ))
    });
    assert!(whole.0 == 0 || kind(whole.0) == 1);
}

#[test]
fn two_to_the_53_plus_1_is_an_error() {
    let mut detail = c::RmStatsErrorDetail::default();
    let (code, _) = real(|o| go!(c::rm_stats_kolmogorov_sf_i64(BIG, o, &raw mut detail)));
    assert_eq!(kind(code), 1);
    assert_eq!(code >> 8, 1, "the first parameter");
    assert_eq!(detail.code, code);
    let (code, _) = real(|o| {
        go!(c::rm_stats_kolmogorov_sf_ratio(
            ratio(BIG, 1),
            o,
            &raw mut detail
        ))
    });
    assert_eq!(kind(code), 1, "an integer ratio must not silently round");
    assert_eq!(detail.code, code);
    assert_eq!(code >> 8, 1);
    for (num, den) in [(BIG * 2, 2), (-BIG, -1)] {
        let (code, _) = real(|o| {
            go!(c::rm_stats_kolmogorov_sf_ratio(
                ratio(num, den),
                o,
                null_mut()
            ))
        });
        assert_eq!(kind(code), 1, "a reduced integer ratio must remain exact");
    }
    for (num, den) in [(BIG - 1, 1), (i64::MIN, -1), (i64::MAX, 2)] {
        let (code, _) = real(|o| {
            go!(c::rm_stats_kolmogorov_sf_ratio(
                ratio(num, den),
                o,
                null_mut()
            ))
        });
        assert_eq!(
            code, 0,
            "exact integers and noninteger ratios remain supported"
        );
    }

    let (code, _) = real(|o| go!(c::rm_stats_kolmogorov_sf_i64(BIG - 1, o, null_mut())));
    assert_eq!(code, 0, "2^53 is exact");
    let (code, _) = ttest(|o| {
        go!(c::rm_stats_t_test_one_sample_from_summary_i64(
            BIG,
            2,
            9,
            4,
            1,
            o,
            null_mut()
        ))
    });
    assert_eq!(kind(code), 1);
}

#[test]
fn a_denominator_of_0_is_an_error() {
    let (code, _) = real(|o| go!(c::rm_stats_kuiper_sf_ratio(ratio(1, 0), o, null_mut())));
    assert_eq!(kind(code), 1);
    let (code, _) = real(|o| {
        go!(c::rm_stats_anderson_darling_sf_at_ratio(
            ratio(1, 1),
            1,
            ratio(1, 0),
            o,
            null_mut()
        ))
    });
    assert_eq!(kind(code), 1);
    assert_eq!(code >> 8, 3, "the third parameter");
}

#[test]
fn a_null_output_and_a_value_above_the_f32_range() {
    let code = go!(c::rm_stats_kolmogorov_sf_ratio(
        ratio(1, 1),
        null_mut(),
        null_mut()
    ));
    assert_eq!(kind(code), 3);
    let code = go!(c::rm_stats_fisher_odds_ratio_interval_i64(
        core::ptr::null(),
        1,
        0,
        null_mut(),
        null_mut()
    ));
    assert_eq!(kind(code), 3);
    // The largest finite f32 is accepted; overflow to infinity must be refused.
    let mut out = 0.0_f32;
    let code = go!(c::rm_stats_kolmogorov_sf_f32(
        f32::MAX,
        &raw mut out,
        null_mut()
    ));
    assert_eq!(code, 0);
    out = 7.0;
    let code = go!(c::rm_stats_kolmogorov_sf_f32(
        f32::MAX * 2.0,
        &raw mut out,
        null_mut()
    ));
    assert_eq!(kind(code), 1);
    assert_eq!(out, 7.0, "an error leaves the output untouched");
    // An integer ratio that f64 cannot hold is refused before calling the plain function.
    let (code, _) = real(|o| {
        go!(c::rm_stats_kolmogorov_sf_ratio(
            ratio(i64::MAX, 1),
            o,
            null_mut()
        ))
    });
    assert_eq!(kind(code), 1);
}

#[test]
fn each_form_of_the_list_exists_or_has_a_reason() {
    let root = format!("{}/..", env!("CARGO_MANIFEST_DIR"));
    let header =
        std::fs::read_to_string(format!("{root}/capi/include/ricemath_descriptive_stats.h"))
            .unwrap();
    let list = std::fs::read_to_string(format!("{root}/docs/number-forms.tsv")).unwrap();
    let report = std::fs::read_to_string(format!("{root}/docs/c-number-forms.tsv")).unwrap();
    for row in list.lines().skip(1) {
        let cells: Vec<&str> = row.split('\t').collect();
        let name = format!("rm_stats_{}", cells[1]);
        if !header.contains(&format!("{name}(")) {
            continue;
        }
        let reason = report.lines().any(|l| {
            let parts: Vec<&str> = l.split('\t').collect();
            parts[0] == name && parts.get(3).is_some_and(|r| !r.is_empty())
        });
        for (column, suffix) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            let has = header.contains(&format!("{name}{suffix}("));
            assert!(
                cells[column] == "-" || has || reason,
                "{name}{suffix} has no form and no reason"
            );
        }
    }
}
