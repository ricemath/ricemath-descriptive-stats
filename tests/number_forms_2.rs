//! Number forms of t tests, variance tests, sample summaries and signed ranks.

#[test]
fn assigned_lists_are_complete_and_generated() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        eprintln!("number form generator check skipped: repository folders absent");
        return;
    }
    for module in ["t_tests", "variance_tests", "whole_task", "wilcoxon"] {
        let text = std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .expect("module list");
        for row in text.lines().skip(1).filter(|row| !row.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {row}");
            assert!(!cells.contains(&"?"), "{module}: incomplete row {row}");
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason {row}");
            }
        }
    }
    for script in [
        "tools/gen_number_forms.py",
        "tools/check_fixtures.py",
        "tools/bibliography.py",
    ] {
        let status = std::process::Command::new("python3")
            .args(["-I", script, "--check"])
            .current_dir(root)
            .status()
            .expect("Python repository check");
        assert!(status.success(), "{script}");
    }
}

// Given non-dyadic ratios, when converted once, then every returned bit matches the plain call.
#[test]
fn ratios_round_once_and_accept_each_integer_width() {
    use ricemath_descriptive_stats::{Fraction, t_test_one_sample_from_summary_ratio};
    let expected = ricemath_descriptive_stats::t_test_one_sample_from_summary(
        5.0_f64 / 3.0,
        2.0,
        16,
        1.0,
        9.0 / 10.0,
    )
    .unwrap();
    let actual = t_test_one_sample_from_summary_ratio(
        (5, 3),
        2_i32,
        16,
        1_u64,
        Fraction::new(9, 10).unwrap(),
    )
    .unwrap();
    assert_eq!(actual, expected);
    assert_eq!(actual.statistic.to_bits(), expected.statistic.to_bits());
    assert_eq!(actual.ci_low.to_bits(), expected.ci_low.to_bits());
    assert_eq!(actual.ci_high.to_bits(), expected.ci_high.to_bits());
    assert_eq!(
        t_test_one_sample_from_summary_ratio((5, 3), 2_u32, 16, 1_i64, (9, 10)),
        Ok(expected)
    );
}

// Given invalid exact numbers or short work, when a form runs, then it returns a named error.
#[test]
fn invalid_ratios_and_short_scratch_are_rejected() {
    use ricemath_descriptive_stats::{Error, t_test_one_sample_ratio};
    for (data, work_len, name) in [
        (&[(1, 0), (2, 1)][..], 2, "x"),
        (&[(1, 1), (2, 1)][..], 1, "work"),
    ] {
        let mut work = vec![0.0; work_len];
        let err = t_test_one_sample_ratio(data, 0_i32, (9, 10), &mut work).unwrap_err();
        assert!(matches!(err, Error::InvalidInput { name: found, .. } if found == name));
    }
    let err = t_test_one_sample_ratio(
        &[9_007_199_254_740_993_u64, 2],
        0_i32,
        (9, 10),
        &mut [0.0; 2],
    )
    .unwrap_err();
    assert!(matches!(err, Error::InvalidInput { name: "x", .. }));
}

// Given documented group inputs, when using the native f32 APIs, then all four modules work.
#[test]
fn native_f32_forms_remain_callable() {
    use ricemath_descriptive_stats::{Alternative, Method, ZeroMethod};
    use ricemath_descriptive_stats::{variance_tests, whole_task};
    let a = [1.0_f32, 2.0, 3.0, 4.0];
    let b = [1.0_f32, 5.0, 9.0, 13.0];
    let groups = [&a[..], &b[..]];
    assert!(ricemath_descriptive_stats::t_test_one_sample(&a, 0.0, 0.9).is_ok());
    assert!(variance_tests::levene(&groups, variance_tests::Centre::Mean, &mut [0.0; 8]).is_ok());
    assert!(variance_tests::brown_forsythe(&groups, &mut [0.0; 8]).is_ok());
    assert!(variance_tests::bartlett(&groups).is_ok());
    assert!(whole_task::describe_sample(&a, 0.9, &mut [0.0; 4]).is_ok());
    assert!(
        ricemath_descriptive_stats::wilcoxon(
            &a,
            ZeroMethod::Wilcox,
            Alternative::Greater,
            Method::Exact,
            false,
            &mut [0.0; 6],
        )
        .is_ok()
    );
}
