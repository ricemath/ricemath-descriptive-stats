//! Stateless C boundary for ricemath statistics.

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use core::ptr;

    macro_rules! check {
        ($test:ident, $t:ty, $result:ty, $call:ident, $fixture:literal) => {
            #[test]
            fn $test() -> Result<(), Box<dyn core::error::Error>> {
                let row = include_str!($fixture).lines().find(|s| s.starts_with("pearson_test\tgreater\t1.0,1.0")).ok_or("fixture")?;
                let mut columns = row.split('\t').skip(2);
                let parse = |s: &str| s.split(',').map(str::parse::<$t>).collect::<Result<std::vec::Vec<_>, _>>();
                let x = parse(columns.next().ok_or("x")?)?;
                let y = parse(columns.next().ok_or("y")?)?;
                let expected = ricemath_stats::correlation::pearson_test(&x, &y, Alternative::Greater)?;
                let mut out = <$result>::default();
                let mut detail = RmStatsErrorDetail::default();
                // SAFETY: slices and distinct writable outputs are valid for this call.
                let code = unsafe { $call(x.as_ptr(), x.len(), y.as_ptr(), y.len(), 2, &raw mut out, &raw mut detail) };
                assert_eq!(code, 0);
                assert_eq!(out.statistic.to_bits(), expected.statistic.to_bits());
                assert_eq!(out.p_value.to_bits(), expected.p_value.to_bits());
                assert_eq!(detail, RmStatsErrorDetail::default());
                let saved = out;
                // SAFETY: the buffers remain valid; the short length triggers a core error.
                let code = unsafe { $call(x.as_ptr(), 1, y.as_ptr(), y.len(), 0, &raw mut out, &raw mut detail) };
                assert_eq!(code, RM_STATS_INVALID_INPUT + 256);
                assert_eq!(out, saved);
                assert_eq!(detail.code, code);
                assert_eq!(detail.field, text("x"));
                assert_eq!(detail.reason, text("has too few values"));
                // SAFETY: null detail is permitted; other buffers are valid.
                assert_eq!(unsafe { $call(x.as_ptr(), 1, y.as_ptr(), y.len(), 0, &raw mut out, ptr::null_mut()) }, code);
                // SAFETY: null output is detected before any output access.
                let code = unsafe { $call(x.as_ptr(), 1, y.as_ptr(), y.len(), 99, ptr::null_mut(), &raw mut detail) };
                assert_eq!(code, RM_STATS_NULL_POINTER + 256 * 6);
                assert_eq!(detail.field, text("out"));
                assert_eq!(detail.reason, text("the pointer is null"));
                // SAFETY: null inputs are detected before slice construction.
                let code = unsafe { $call(ptr::null(), 0, ptr::null(), 0, 99, ptr::null_mut(), &raw mut detail) };
                assert_eq!(code, RM_STATS_NULL_POINTER + 256);
                assert_eq!(detail.field, text("x"));
                assert_eq!(size_of::<$result>(), 2 * size_of::<$t>());
                assert_eq!(offset_of!($result, statistic), 0);
                assert_eq!(offset_of!($result, p_value), size_of::<$t>());
                Ok(())
            }
        };
    }
    check!(pearson_f64, f64, RmStatsTestResult, rm_stats_pearson_test, "../../tests/data/correlation_tests.tsv");
    check!(pearson_f32, f32, RmStatsTestResultF32, rm_stats_pearson_test_f32, "../../tests/data/correlation_tests_f32.tsv");

    #[test]
    fn detail_layout() {
        assert_eq!(size_of::<RmStatsErrorDetail>(), 208);
        assert_eq!([offset_of!(RmStatsErrorDetail, code), offset_of!(RmStatsErrorDetail, set), offset_of!(RmStatsErrorDetail, expected), offset_of!(RmStatsErrorDetail, found), offset_of!(RmStatsErrorDetail, index), offset_of!(RmStatsErrorDetail, expected_value), offset_of!(RmStatsErrorDetail, found_value), offset_of!(RmStatsErrorDetail, field), offset_of!(RmStatsErrorDetail, reason)], [0, 4, 8, 16, 24, 32, 40, 48, 80]);
    }
}
