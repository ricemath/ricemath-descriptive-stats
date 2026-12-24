//! Given reference rows, the C exports of regression, histogram and autocorrelation match the core bits.
#![cfg(test)]
use ricemath_descriptive_stats::{autocorr as ac, histogram as hg, regression as rg};
use ricemath_descriptive_stats_capi as c;

const DATA: [f64; 9] = [1.0, 2.0, 3.5, 4.0, 5.25, 6.0, 7.5, 8.0, 9.0];
const VALS: [f64; 9] = [2.0, 4.5, 5.0, 8.25, 9.0, 12.5, 13.0, 16.25, 17.0];
const EDGES: [f64; 4] = [0.0, 3.0, 6.0, 10.0];

fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.to_bits() == q.to_bits())
}

#[test]
fn line_fit_matches_core() -> Result<(), ricemath_descriptive_stats::Error> {
    let expected = rg::linear_fit(&DATA, &VALS)?;
    let mut out = c::RmStatsLineFit::<f64>::default();
    // SAFETY: all pointers are valid for the stated lengths; detail may be null.
    let code = unsafe {
        c::rm_stats_linear_fit(
            DATA.as_ptr(),
            9,
            VALS.as_ptr(),
            9,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out.slope.to_bits(), expected.slope.to_bits());
    assert_eq!(out.p_slope.to_bits(), expected.p_slope.to_bits());
    assert_eq!(out.df.to_bits(), expected.df.to_bits());
    let mut detail = c::RmStatsErrorDetail::default();
    // SAFETY: as above; the length 1 is invalid and must give an error code.
    let bad = unsafe {
        c::rm_stats_linear_fit(
            DATA.as_ptr(),
            1,
            VALS.as_ptr(),
            1,
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(bad, c::RM_STATS_INVALID_INPUT + 256);
    Ok(())
}

#[test]
fn band_poly_and_sen_match_core() -> Result<(), ricemath_descriptive_stats::Error> {
    let band = rg::linear_band(&DATA, &VALS, 5.0, 0.95)?;
    let mut out = c::RmStatsBand::<f64>::default();
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_linear_band(
            DATA.as_ptr(),
            9,
            VALS.as_ptr(),
            9,
            5.0,
            0.95,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out.pred_upper.to_bits(), band.pred_upper.to_bits());
    let mut work = vec![0.0; c::rm_stats_fit_work_len(9, 3)];
    let (mut coef, mut se) = ([0.0; 3], [0.0; 3]);
    let mut summary = c::RmStatsFitSummary::<f64>::default();
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_poly_fit(
            DATA.as_ptr(),
            9,
            VALS.as_ptr(),
            9,
            2,
            5.0,
            work.as_mut_ptr(),
            work.len(),
            coef.as_mut_ptr(),
            3,
            se.as_mut_ptr(),
            3,
            &raw mut summary,
            core::ptr::null_mut(),
        )
    };
    let (mut work2, mut coef2, mut se2) = (vec![0.0; work.len()], [0.0; 3], [0.0; 3]);
    let expected = rg::poly_fit(&DATA, &VALS, 2, 5.0, &mut work2, &mut coef2, &mut se2)?;
    assert_eq!(code, 0);
    assert!(same(&coef, &coef2) && same(&se, &se2));
    assert_eq!(summary.r_squared.to_bits(), expected.r_squared.to_bits());
    let mut sen_work = vec![0.0; c::rm_stats_theil_sen_work_len(9)];
    let mut sen = c::RmStatsTheilSen::<f64>::default();
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_theil_sen(
            DATA.as_ptr(),
            9,
            VALS.as_ptr(),
            9,
            0.9,
            sen_work.as_mut_ptr(),
            sen_work.len(),
            &raw mut sen,
            core::ptr::null_mut(),
        )
    };
    let mut sen_work2 = vec![0.0; sen_work.len()];
    let want = rg::theil_sen(&DATA, &VALS, 0.9, &mut sen_work2)?;
    assert_eq!(code, 0);
    assert_eq!(sen.slope_upper.to_bits(), want.slope_upper.to_bits());
    Ok(())
}

#[test]
fn histogram_and_density_match_core() -> Result<(), ricemath_descriptive_stats::Error> {
    let mut counts = [0usize; 3];
    let mut want = [0usize; 3];
    let inside_want = hg::histogram_counts(&DATA, &EDGES, &mut want)?;
    let mut inside = 0usize;
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_histogram_counts(
            DATA.as_ptr(),
            9,
            EDGES.as_ptr(),
            4,
            counts.as_mut_ptr(),
            3,
            &raw mut inside,
            core::ptr::null_mut(),
        )
    };
    assert_eq!((code, counts, inside), (0, want, inside_want));
    let mut density = [0.0; 3];
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_histogram_equal_density(
            DATA.as_ptr(),
            9,
            0.0,
            10.0,
            3,
            counts.as_mut_ptr(),
            3,
            density.as_mut_ptr(),
            3,
            core::ptr::null_mut(),
        )
    };
    let mut expected = [0.0; 3];
    hg::histogram_equal_density(&DATA, 0.0, 10.0, 3, &mut want, &mut expected)?;
    assert_eq!(code, 0);
    assert!(same(&density, &expected));
    // SAFETY: the bin count 0 is invalid; the code must name the parameter `bins`.
    let bad = unsafe {
        c::rm_stats_histogram_equal_counts(
            DATA.as_ptr(),
            9,
            0.0,
            10.0,
            0,
            counts.as_mut_ptr(),
            3,
            &raw mut inside,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(bad, c::RM_STATS_INVALID_INPUT + 256 * 5);
    Ok(())
}

#[test]
fn kde_widths_and_lags_match_core() -> Result<(), ricemath_descriptive_stats::Error> {
    let (mut width, mut kde, mut ljung) = (0.0, 0.0, 0.0);
    // SAFETY: all pointers are valid for the stated lengths.
    let c1 = unsafe {
        c::rm_stats_bin_width_sturges(DATA.as_ptr(), 9, &raw mut width, core::ptr::null_mut())
    };
    // SAFETY: all pointers are valid for the stated lengths.
    let c2 = unsafe {
        c::rm_stats_kde_gaussian(
            DATA.as_ptr(),
            9,
            1.5,
            4.0,
            &raw mut kde,
            core::ptr::null_mut(),
        )
    };
    // SAFETY: all pointers are valid for the stated lengths.
    let c3 = unsafe {
        c::rm_stats_ljung_box(DATA.as_ptr(), 9, 3, &raw mut ljung, core::ptr::null_mut())
    };
    let codes = [c1, c2, c3];
    assert_eq!(codes, [0, 0, 0]);
    assert_eq!(width.to_bits(), hg::bin_width_sturges(&DATA)?.to_bits());
    assert_eq!(kde.to_bits(), hg::kde_gaussian(&DATA, 1.5, 4.0)?.to_bits());
    assert_eq!(ljung.to_bits(), ac::ljung_box(&DATA, 3)?.to_bits());
    let (mut out, mut want) = ([0.0; 4], [0.0; 4]);
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        c::rm_stats_autocorrelation_unbiased(
            DATA.as_ptr(),
            9,
            3,
            out.as_mut_ptr(),
            4,
            core::ptr::null_mut(),
        )
    };
    ac::autocorrelation_unbiased(&DATA, 3, &mut want)?;
    assert_eq!(code, 0);
    assert!(same(&out, &want));
    // SAFETY: the output buffer is too short on purpose; the code must name `out`.
    let bad = unsafe {
        c::rm_stats_autocorrelation_unbiased(
            DATA.as_ptr(),
            9,
            3,
            out.as_mut_ptr(),
            2,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(bad, c::RM_STATS_INVALID_INPUT + 256 * 4);
    Ok(())
}
