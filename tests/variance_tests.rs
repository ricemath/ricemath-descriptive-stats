//! Tests of `variance_tests`. Reference values come from `tools/oracle/gen_variance_tests.py`
//! (`tests/fixtures/variance_tests.tsv`); none is typed by hand.

use ricemath_descriptive_stats::Error;
use ricemath_descriptive_stats::variance_tests::{
    Centre, bartlett, bartlett_from_summary, brown_forsythe, f_test_variances, levene,
};

struct Row {
    kind: String,
    centre: String,
    groups: Vec<Vec<f64>>,
    cols: Vec<String>,
}

fn rows() -> Vec<Row> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/variance_tests.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("kind"))
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            Row {
                kind: c[0].to_owned(),
                centre: c[1].to_owned(),
                groups: c[2]
                    .split(';')
                    .map(|g| g.split(',').map(|v| v.parse().unwrap()).collect())
                    .collect(),
                cols: c[3..].iter().map(|s| (*s).to_owned()).collect(),
            }
        })
        .collect()
}

fn close(got: f64, want: &str, tol: f64) {
    let w: f64 = want.parse().unwrap();
    assert!(
        (got - w).abs() <= tol * w.abs().max(f64::MIN_POSITIVE),
        "got {got}, want {w}"
    );
}

fn cnt(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn centre(name: &str) -> Centre<f64> {
    match name {
        "mean" => Centre::Mean,
        "median" => Centre::Median,
        "trim:1/4" => Centre::Trimmed(0.25),
        "trim:1/10" => Centre::Trimmed(0.1),
        _ => panic!("centre {name}"),
    }
}

#[test]
fn levene_matches_the_oracle() {
    let mut count = 0;
    for r in rows().iter().filter(|r| r.kind == "levene") {
        let refs: Vec<&[f64]> = r.groups.iter().map(Vec::as_slice).collect();
        let mut work = vec![0.0; r.groups.iter().map(Vec::len).sum()];
        let got = levene(&refs, centre(&r.centre), &mut work).unwrap();
        close(got.statistic, &r.cols[0], 1e-11);
        close(got.df1, &r.cols[1], 0.0);
        close(got.df2, &r.cols[2], 0.0);
        close(got.p, &r.cols[3], 1e-9);
        count += 1;
    }
    assert!(count >= 30);
}

#[test]
fn brown_forsythe_is_levene_with_the_median() {
    for r in rows()
        .iter()
        .filter(|r| r.kind == "levene" && r.centre == "median")
    {
        let refs: Vec<&[f64]> = r.groups.iter().map(Vec::as_slice).collect();
        let mut work = vec![0.0; r.groups.iter().map(Vec::len).sum()];
        let a = brown_forsythe(&refs, &mut work).unwrap();
        close(a.statistic, &r.cols[0], 1e-11);
        let b = levene(&refs, Centre::Median, &mut work).unwrap();
        assert_eq!(a, b);
    }
}

#[test]
fn bartlett_matches_the_oracle() {
    let mut count = 0;
    for r in rows().iter().filter(|r| r.kind == "bartlett") {
        let refs: Vec<&[f64]> = r.groups.iter().map(Vec::as_slice).collect();
        let got = bartlett(&refs).unwrap();
        close(got.statistic, &r.cols[0], 1e-11);
        close(got.p, &r.cols[3], 1e-9);
        // The summary form agrees with the data form.
        let n: Vec<usize> = r.groups.iter().map(Vec::len).collect();
        let v: Vec<f64> = r
            .groups
            .iter()
            .map(|g| {
                let m = g.iter().sum::<f64>() / cnt(g.len());
                g.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / cnt(g.len() - 1)
            })
            .collect();
        let s = bartlett_from_summary(&n, &v).unwrap();
        close(s.statistic, &r.cols[0], 1e-10);
        count += 1;
    }
    assert!(count >= 30);
}

#[test]
fn f_test_matches_the_oracle() {
    let mut count = 0;
    for r in rows().iter().filter(|r| r.kind == "ftest") {
        let got = f_test_variances(&r.groups[0], &r.groups[1]).unwrap();
        close(got.statistic, &r.cols[0], 1e-11);
        close(got.p_less, &r.cols[3], 1e-9);
        close(got.p_greater, &r.cols[4], 1e-9);
        let two = (2.0 * got.p_less.min(got.p_greater)).min(1.0);
        assert!((got.p_two_sided - two).abs() < 1e-15);
        count += 1;
    }
    assert!(count >= 4);
}

#[test]
fn f32_forms_work() {
    let (a, b) = ([1.0_f32, 2.0, 3.0, 4.0], [1.0_f32, 5.0, 9.0, 13.0]);
    let r = bartlett(&[&a, &b]).unwrap();
    assert!(r.p > 0.0 && r.p < 1.0);
}

#[test]
fn invalid_inputs_give_errors() {
    let a = [1.0_f64, 2.0, 3.0];
    let mut work = [0.0; 6];
    let one: [&[f64]; 1] = [&a];
    assert!(matches!(
        levene(&one, Centre::Mean, &mut work),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(bartlett(&one), Err(Error::InvalidInput { .. })));
    let short = [1.0_f64];
    assert!(matches!(
        levene(&[&a, &short], Centre::Mean, &mut work),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        bartlett(&[&a, &short]),
        Err(Error::InvalidInput { .. })
    ));
    let nan = [1.0, f64::NAN];
    assert!(matches!(
        levene(&[&a, &nan], Centre::Mean, &mut work),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        f_test_variances(&a, &nan),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        f_test_variances(&short, &a),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn short_work_bad_trim_and_zero_variance_give_errors() {
    let (a, b) = ([1.0_f64, 2.0, 3.0], [4.0, 6.0, 9.0]);
    let mut work = [0.0; 6];
    // A work slice that is too short, and a bad trim fraction.
    assert_eq!(
        levene(&[&a, &b], Centre::Mean, &mut work[..5]),
        Err(Error::InvalidInput {
            name: "work",
            reason: "is too short"
        })
    );
    assert!(matches!(
        levene(&[&a, &b], Centre::Trimmed(0.5), &mut work),
        Err(Error::InvalidInput { .. })
    ));
    // Zero variance and equal Z values.
    let flat = [2.0, 2.0, 2.0];
    assert!(matches!(bartlett(&[&a, &flat]), Err(Error::NoValue { .. })));
    assert!(matches!(
        f_test_variances(&a, &flat),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        levene(&[&flat, &flat], Centre::Mean, &mut work),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn summary_form_invalid_inputs_give_errors() {
    // Summary form.
    assert!(matches!(
        bartlett_from_summary(&[5], &[1.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        bartlett_from_summary(&[5, 5], &[1.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        bartlett_from_summary(&[5, 1], &[1.0, 1.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        bartlett_from_summary(&[5, 5], &[1.0, 0.0]),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        bartlett_from_summary(&[5, 5], &[1.0, f64::NAN]),
        Err(Error::InvalidInput { .. })
    ));
}
