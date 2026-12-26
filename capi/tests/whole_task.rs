//! Given worked samples, when the C exports of the whole-task functions run, then each field has the bits of the Rust result, an absent field is NaN with its flag 0, a bad input names its argument and a null pointer is refused.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_descriptive_stats::whole_task as w;
use ricemath_descriptive_stats_capi as c;

const A: [f64; 8] = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
const X: [f64; 5] = [5.1, 4.9, 5.6, 5.8, 6.0];
const Y: [f64; 6] = [4.2, 4.4, 4.8, 4.1, 4.6, 4.5];
const B: [f64; 5] = [120.0, 132.0, 128.0, 141.0, 135.0];
const F: [f64; 5] = [115.0, 128.0, 127.0, 133.0, 130.0];

fn field(d: &c::RmStatsErrorDetail) -> String {
    let b: Vec<u8> = d
        .field
        .iter()
        .take_while(|v| **v != 0)
        .map(|v| v.to_ne_bytes()[0])
        .collect();
    String::from_utf8(b).unwrap()
}

fn describe(
    d: &[f64],
    conf: f64,
    work: &mut [f64],
    det: &mut c::RmStatsErrorDetail,
) -> (i32, c::RmStatsSampleSummary) {
    let mut out = c::RmStatsSampleSummary::default();
    // SAFETY: valid buffers for the stated lengths.
    let code = unsafe {
        c::rm_stats_describe_sample(
            d.as_ptr(),
            d.len(),
            conf,
            work.as_mut_ptr(),
            work.len(),
            &raw mut out,
            det,
        )
    };
    (code, out)
}

#[test]
fn describe_has_the_bits_of_rust() {
    let mut work = [0.0; 8];
    let mut det = c::RmStatsErrorDetail::default();
    let (code, o) = describe(&A, 0.95, &mut work, &mut det);
    assert_eq!(code, 0);
    let r = w::describe_sample(&A, 0.95, &mut [0.0; 8]).unwrap();
    assert_eq!(o.count, 8);
    for (a, b) in [
        (o.mean, r.mean),
        (o.variance, r.variance),
        (o.std_dev, r.std_dev),
        (o.std_error, r.std_error),
        (o.mean_low, r.mean_low),
        (o.mean_high, r.mean_high),
        (o.q1, r.q1),
        (o.median, r.median),
        (o.q3, r.q3),
        (o.iqr, r.iqr),
        (o.smallest, r.smallest),
        (o.largest, r.largest),
    ] {
        assert_eq!(a.to_bits(), b.to_bits());
    }
    assert_eq!((o.has_skewness, o.has_kurtosis), (1, 1));
    assert_eq!(o.skewness.to_bits(), r.skewness.unwrap().to_bits());
    assert_eq!(o.kurtosis.to_bits(), r.kurtosis.unwrap().to_bits());
}

#[test]
fn describe_absent_shape_is_nan_with_flag_zero() {
    let mut det = c::RmStatsErrorDetail::default();
    let (code, o) = describe(&[1.0, 2.0], 0.95, &mut [0.0; 2], &mut det);
    assert_eq!(code, 0);
    let r = w::describe_sample(&[1.0, 2.0], 0.95, &mut [0.0; 2]).unwrap();
    assert_eq!(
        (o.has_skewness, o.skewness.is_nan()),
        (i32::from(r.skewness.is_some()), r.skewness.is_none())
    );
    assert_eq!(
        (o.has_kurtosis, o.kurtosis.is_nan()),
        (i32::from(r.kurtosis.is_some()), r.kurtosis.is_none())
    );
}

#[test]
fn describe_bad_input_names_the_argument() {
    let mut det = c::RmStatsErrorDetail::default();
    for (conf, name) in [(1.5, "confidence"), (f64::NAN, "confidence")] {
        let (code, _) = describe(&A, conf, &mut [0.0; 8], &mut det);
        assert_ne!(code, 0);
        assert_eq!(field(&det), name);
    }
    let (code, _) = describe(&[1.0, f64::INFINITY], 0.95, &mut [0.0; 2], &mut det);
    assert_ne!(code, 0);
    assert_eq!(field(&det), "data");
    let (code, _) = describe(&A, 0.95, &mut [0.0; 3], &mut det);
    assert_ne!(code, 0);
    assert_eq!(field(&det), "work");
}

#[test]
fn describe_null_pointer_is_refused() {
    let mut out = c::RmStatsSampleSummary::default();
    let mut work = [0.0; 8];
    let mut det = c::RmStatsErrorDetail::default();
    // SAFETY: the null data pointer is checked by the export; the other buffers are valid.
    let code = unsafe {
        c::rm_stats_describe_sample(
            null(),
            8,
            0.95,
            work.as_mut_ptr(),
            8,
            &raw mut out,
            &raw mut det,
        )
    };
    assert_eq!(code & 0xff, c::RM_STATS_NULL_POINTER);
    assert_eq!(field(&det), "data");
    // SAFETY: the null work pointer is checked by the export.
    let code = unsafe {
        c::rm_stats_describe_sample(A.as_ptr(), 8, 0.95, null_mut(), 8, &raw mut out, null_mut())
    };
    assert_eq!(code & 0xff, c::RM_STATS_NULL_POINTER);
}

#[test]
fn groups_have_the_bits_of_rust_and_refuse_bad_input() {
    let mut o = c::RmStatsGroupComparison::default();
    let mut det = c::RmStatsErrorDetail::default();
    // SAFETY: valid buffers for the stated lengths.
    let code = unsafe {
        c::rm_stats_compare_two_groups(X.as_ptr(), 5, Y.as_ptr(), 6, 0.95, &raw mut o, &raw mut det)
    };
    assert_eq!(code, 0);
    let r = w::compare_two_groups(&X, &Y, 0.95).unwrap();
    assert_eq!((o.count_x, o.count_y), (5, 6));
    for (a, b) in [
        (o.mean_x, r.mean_x),
        (o.mean_y, r.mean_y),
        (o.difference, r.difference),
        (o.t, r.t),
        (o.df, r.df),
        (o.p_two_sided, r.p_two_sided),
        (o.difference_low, r.difference_low),
        (o.difference_high, r.difference_high),
        (o.cohen_d, r.cohen_d),
        (o.hedges_g, r.hedges_g),
        (o.g_low, r.g_low),
        (o.g_high, r.g_high),
    ] {
        assert_eq!(a.to_bits(), b.to_bits());
    }
    let bad = [f64::NAN, 1.0];
    // SAFETY: valid buffers for the stated lengths.
    let code = unsafe {
        c::rm_stats_compare_two_groups(
            X.as_ptr(),
            5,
            bad.as_ptr(),
            2,
            0.95,
            &raw mut o,
            &raw mut det,
        )
    };
    assert_ne!(code, 0);
    assert_eq!(field(&det), "y");
    // SAFETY: the null pointer is checked by the export.
    let code = unsafe {
        c::rm_stats_compare_two_groups(null(), 5, Y.as_ptr(), 6, 0.95, &raw mut o, &raw mut det)
    };
    assert_eq!(code & 0xff, c::RM_STATS_NULL_POINTER);
    assert_eq!(field(&det), "x");
}

#[test]
fn paired_has_the_bits_of_rust_and_refuses_bad_input() {
    let mut o = c::RmStatsPairedComparison::default();
    let mut det = c::RmStatsErrorDetail::default();
    // SAFETY: valid buffers for the stated lengths.
    let code = unsafe {
        c::rm_stats_compare_paired(B.as_ptr(), 5, F.as_ptr(), 5, 0.95, &raw mut o, &raw mut det)
    };
    assert_eq!(code, 0);
    let r = w::compare_paired(&B, &F, 0.95).unwrap();
    assert_eq!(o.count, 5);
    for (a, b) in [
        (o.mean_difference, r.mean_difference),
        (o.sd_difference, r.sd_difference),
        (o.t, r.t),
        (o.df, r.df),
        (o.p_two_sided, r.p_two_sided),
        (o.difference_low, r.difference_low),
        (o.difference_high, r.difference_high),
        (o.effect_dz, r.effect_dz),
        (o.dz_low, r.dz_low),
        (o.dz_high, r.dz_high),
    ] {
        assert_eq!(a.to_bits(), b.to_bits());
    }
    // SAFETY: valid buffers; the lengths differ on purpose.
    let code = unsafe {
        c::rm_stats_compare_paired(B.as_ptr(), 5, F.as_ptr(), 4, 0.95, &raw mut o, &raw mut det)
    };
    assert_ne!(code, 0);
    assert_eq!(field(&det), "after");
    // SAFETY: the null pointer is checked by the export.
    let code = unsafe {
        c::rm_stats_compare_paired(B.as_ptr(), 5, F.as_ptr(), 5, 0.95, null_mut(), &raw mut det)
    };
    assert_eq!(code & 0xff, c::RM_STATS_NULL_POINTER);
}
