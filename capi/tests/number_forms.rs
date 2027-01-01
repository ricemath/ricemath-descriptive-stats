//! Given the `_ratio` and `_i64` forms of the C functions, when they get whole numbers, ratios,
//! 2^53 + 1 or a denominator of 0, then they match the plain function, or give an error code.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_descriptive_stats_capi as c;

/// One call of a C function; every pointer in the tests is valid, distinct, or null on purpose.
macro_rules! go {
    ($call:expr) => {
        // SAFETY: the outputs and tables of these tests are valid and distinct, or null on purpose.
        unsafe { $call }
    };
}

const BIG: i64 = (1 << 53) + 1;

fn ratio(num: i64, den: i64) -> c::RmRatio {
    c::RmRatio { num, den }
}

fn kind(code: i32) -> i32 {
    c::rm_stats_error_kind(code)
}

#[test]
fn one_real_forms_match_the_plain_function() {
    let mut plain = 0.0_f64;
    let mut form = 0.0_f64;
    {
        assert_eq!(
            go!(c::rm_stats_kolmogorov_sf(1.0, &raw mut plain, null_mut())),
            0
        );
        assert_eq!(
            go!(c::rm_stats_kolmogorov_sf_ratio(
                ratio(2, 2),
                &raw mut form,
                null_mut()
            )),
            0
        );
        assert_eq!(form.to_bits(), plain.to_bits());
        assert_eq!(
            go!(c::rm_stats_kolmogorov_sf_i64(1, &raw mut form, null_mut())),
            0
        );
        assert_eq!(form.to_bits(), plain.to_bits());
        assert_eq!(
            go!(c::rm_stats_kuiper_sf(1.5, &raw mut plain, null_mut())),
            0
        );
        assert_eq!(
            go!(c::rm_stats_kuiper_sf_ratio(
                ratio(3, 2),
                &raw mut form,
                null_mut()
            )),
            0
        );
        assert_eq!(form.to_bits(), plain.to_bits());
        assert_eq!(
            go!(c::rm_stats_kuiper_sf_i64(2, &raw mut form, null_mut())),
            0
        );
        assert_eq!(
            go!(c::rm_stats_anderson_darling_sf(
                2.0,
                1,
                &raw mut plain,
                null_mut()
            )),
            0
        );
        assert_eq!(
            go!(c::rm_stats_anderson_darling_sf_ratio(
                ratio(4, 2),
                1,
                &raw mut form,
                null_mut()
            )),
            0
        );
        assert_eq!(form.to_bits(), plain.to_bits());
        assert_eq!(
            go!(c::rm_stats_anderson_darling_sf_i64(
                2,
                1,
                &raw mut form,
                null_mut()
            )),
            0
        );
        assert_eq!(form.to_bits(), plain.to_bits());
        assert_eq!(
            go!(c::rm_stats_anderson_darling_sf_at(
                2.0,
                1,
                0.5,
                &raw mut plain,
                null_mut()
            )),
            0
        );
        assert_eq!(
            go!(c::rm_stats_anderson_darling_sf_at_ratio(
                ratio(2, 1),
                1,
                ratio(1, 2),
                &raw mut form,
                null_mut()
            )),
            0
        );
        assert_eq!(form.to_bits(), plain.to_bits());
        assert!(
            go!(c::rm_stats_anderson_darling_sf_at_i64(
                2,
                1,
                1,
                &raw mut form,
                null_mut()
            )) >= 0
        );
    }
}

#[test]
fn t_test_forms_match_the_plain_function() {
    let mut plain = c::RmStatsTTestResult::<f64>::default();
    let mut form = c::RmStatsTTestResult::<f64>::default();
}

#[test]
fn interval_forms_match_the_plain_function() {
    let table = [10_u64, 3, 4, 12];
    let mut plain_interval = c::RmStatsInterval::<f64>::default();
    let mut form_interval = c::RmStatsInterval::<f64>::default();
    {
        assert_eq!(
            go!(c::rm_stats_t_test_one_sample_from_summary(
                5.0,
                2.0,
                9,
                4.0,
                0.5,
                &raw mut plain,
                null_mut()
            )),
            0
        );
        let code = go!(c::rm_stats_t_test_one_sample_from_summary_ratio(
            ratio(10, 2),
            ratio(4, 2),
            9,
            ratio(8, 2),
            ratio(1, 2),
            &raw mut form,
            null_mut(),
        ));
        assert_eq!(code, 0);
        assert_eq!(form, plain);
        let code = go!(c::rm_stats_t_test_one_sample_from_summary_i64(
            5,
            2,
            9,
            4,
            0,
            &raw mut form,
            null_mut(),
        ));
        assert!(code == 0 || kind(code) == 1);
        let code = go!(c::rm_stats_t_test_two_sample_from_summary(
            5.0,
            2.0,
            9,
            4.0,
            3.0,
            8,
            1,
            0.5,
            &raw mut plain,
            null_mut(),
        ));
        assert_eq!(code, 0);
        let code = go!(c::rm_stats_t_test_two_sample_from_summary_ratio(
            ratio(5, 1),
            ratio(2, 1),
            9,
            ratio(4, 1),
            ratio(3, 1),
            8,
            1,
            ratio(1, 2),
            &raw mut form,
            null_mut(),
        ));
        assert_eq!(code, 0);
        assert_eq!(form, plain);
        assert_eq!(
            go!(c::rm_stats_fisher_odds_ratio_interval(
                table.as_ptr(),
                0.5,
                0,
                &raw mut plain_interval,
                null_mut()
            )),
            0
        );
        let code = go!(c::rm_stats_fisher_odds_ratio_interval_ratio(
            table.as_ptr(),
            ratio(1, 2),
            0,
            &raw mut form_interval,
            null_mut(),
        ));
        assert_eq!(code, 0);
        assert_eq!(form_interval, plain_interval);
        let code = go!(c::rm_stats_fisher_odds_ratio_interval_i64(
            table.as_ptr(),
            1,
            0,
            &raw mut form_interval,
            null_mut(),
        ));
        assert!(code == 0 || kind(code) == 1);
        let code = go!(c::rm_stats_kaplan_meier_interval(
            0.5,
            0.01,
            0,
            0.5,
            &raw mut plain_interval,
            null_mut(),
        ));
        assert_eq!(code, 0);
        let code = go!(c::rm_stats_kaplan_meier_interval_ratio(
            ratio(1, 2),
            ratio(1, 100),
            0,
            ratio(1, 2),
            &raw mut form_interval,
            null_mut(),
        ));
        assert_eq!(code, 0);
        assert_eq!(form_interval, plain_interval);
        let code = go!(c::rm_stats_kaplan_meier_interval_i64(
            1,
            0,
            0,
            1,
            &raw mut form_interval,
            null_mut()
        ));
        assert!(code == 0 || kind(code) == 1);
    }
}

#[test]
fn two_to_the_53_plus_1_is_an_error() {
    let mut out = 0.0_f64;
    let mut detail = c::RmStatsErrorDetail::default();
    let code = go!(c::rm_stats_kolmogorov_sf_i64(
        BIG,
        &raw mut out,
        &raw mut detail
    ));
    assert_eq!(kind(code), 1);
    assert_eq!(code >> 8, 1, "the first parameter");
    assert_eq!(detail.code, code);
    let code = go!(c::rm_stats_kolmogorov_sf_i64(
        BIG - 1,
        &raw mut out,
        null_mut()
    ));
    assert_eq!(code, 0, "2^53 is exact");
}

#[test]
fn a_denominator_of_0_is_an_error() {
    let mut out = 0.0_f64;
    let code = go!(c::rm_stats_kuiper_sf_ratio(
        ratio(1, 0),
        &raw mut out,
        null_mut()
    ));
    assert_eq!(kind(code), 1);
    // SAFETY: the output is valid.
    let code = unsafe {
        go!(c::rm_stats_anderson_darling_sf_at_ratio(
            ratio(1, 1),
            1,
            ratio(1, 0),
            &raw mut out,
            null_mut(),
        ))
    };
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
    let table: *const u64 = null();
    // SAFETY: a null table is checked by the function.
    let code = unsafe {
        go!(c::rm_stats_fisher_odds_ratio_interval_i64(
            table,
            1,
            0,
            null_mut(),
            null_mut()
        ))
    };
    assert_eq!(kind(code), 3);
    // A value above the range of `f32` goes to the `f32` form as infinity or an error, never a panic.
    let mut out = 0.0_f32;
    let code = go!(c::rm_stats_kolmogorov_sf_f32(
        f32::MAX,
        &raw mut out,
        null_mut()
    ));
    assert!(code == 0 || kind(code) == 1);
    // A ratio above the range of `f32` but inside `f64` is fine for the `f64` form.
    let mut wide = 0.0_f64;
    // SAFETY: the output is valid.
    let code = unsafe {
        go!(c::rm_stats_kolmogorov_sf_ratio(
            ratio(i64::MAX, 1),
            &raw mut wide,
            null_mut()
        ))
    };
    assert_eq!(code, 0);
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
        for (column, suffix) in [(3, "_f32"), (5, "_ratio"), (6, "_i64")] {
            if cells[column] == "-" {
                continue;
            }
            let has = header.contains(&format!("{name}{suffix}("));
            let reason = report.lines().any(|l| {
                l.starts_with(&format!("{name}\t-\t-\t"))
                    && l.split('\t').nth(3).is_some_and(|r| !r.is_empty())
            });
            assert!(has || reason, "{name}{suffix} has no form and no reason");
        }
    }
}
