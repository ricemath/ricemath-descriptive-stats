//! Tests of `categorical`: chi-square and G tests, Cramer's V, phi and `McNemar`.
//! Reference values come from `tools/oracle/gen_categorical.py` (`tests/fixtures/categorical.tsv`);
//! the properties are checked in this file against closed forms.

use ricemath_descriptive_stats::Error;
use ricemath_descriptive_stats::categorical::{
    chi_square_gof, chi_square_gof_uniform, chi_square_independence, cramers_v, expected_counts,
    g_test_gof, g_test_independence, mcnemar, phi_coefficient,
};

fn rows(kind: &str) -> Vec<Vec<String>> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/categorical.tsv"
    );
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|r| r[0] == kind)
        .collect()
}

fn f(s: &str) -> f64 {
    s.parse().unwrap()
}

fn counts(s: &str) -> Vec<u64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

fn close_stat(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-12 * want.abs().max(1e-300),
        "{what}: {got} vs {want}"
    );
}

fn close_p(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-10 * want.abs() + 1e-300,
        "{what}: {got} vs {want}"
    );
}

fn table_args(a: &str) -> (usize, usize, Vec<u64>) {
    let v = counts(a);
    (
        usize::try_from(v[0]).unwrap(),
        usize::try_from(v[1]).unwrap(),
        v[2..].to_vec(),
    )
}

#[test]
fn hand_case_is_fifty_sixty_thirds() {
    let r = chi_square_independence::<f64>(&[10, 20, 30, 40], 2, 2, false).unwrap();
    assert!((r.statistic - 50.0 / 63.0).abs() < 1e-15);
    assert_eq!(r.df, 1.0);
    assert_eq!(r.min_expected, 12.0);
    let mut e = [0.0_f64; 4];
    expected_counts(&[10, 20, 30, 40], 2, 2, &mut e).unwrap();
    assert_eq!(e, [12.0, 18.0, 28.0, 42.0]);
}

#[test]
fn independence_matches_reference() {
    let rs = rows("indep");
    assert!(rs.len() >= 40);
    for r in rs {
        let (nr, nc, rest) = table_args(&r[1]);
        let (yates, t) = (rest[rest.len() - 1] == 1, &rest[..rest.len() - 1]);
        let got = chi_square_independence::<f64>(t, nr, nc, yates).unwrap();
        close_stat(got.statistic, f(&r[2]), &r[1]);
        assert_eq!(got.df, f(&r[3]));
        close_p(got.p_value, f(&r[4]), &r[1]);
        close_stat(got.min_expected, f(&r[5]), &r[1]);
    }
}

#[test]
fn g_independence_matches_reference() {
    for r in rows("gindep") {
        let (nr, nc, t) = table_args(&r[1]);
        let got = g_test_independence::<f64>(&t, nr, nc).unwrap();
        close_stat(got.statistic, f(&r[2]), &r[1]);
        close_p(got.p_value, f(&r[4]), &r[1]);
    }
}

#[test]
fn cramer_and_phi_match_reference() {
    for r in rows("cramer") {
        let (nr, nc, t) = table_args(&r[1]);
        close_stat(cramers_v::<f64>(&t, nr, nc).unwrap(), f(&r[2]), &r[1]);
    }
    for r in rows("phi") {
        let t = counts(&r[1]);
        close_stat(
            phi_coefficient::<f64>(t[0], t[1], t[2], t[3]).unwrap(),
            f(&r[2]),
            &r[1],
        );
    }
}

fn gof_args(a: &str) -> (usize, Vec<u64>, Vec<f64>) {
    let p: Vec<&str> = a.split(';').collect();
    (
        p[0].parse().unwrap(),
        counts(p[1]),
        p[2].split(',').map(f).collect(),
    )
}

#[test]
fn gof_and_g_gof_match_reference() {
    for r in rows("gof") {
        let (par, o, e) = gof_args(&r[1]);
        let got = chi_square_gof::<f64>(&o, &e, par).unwrap();
        close_stat(got.statistic, f(&r[2]), &r[1]);
        assert_eq!(got.df, f(&r[3]));
        close_p(got.p_value, f(&r[4]), &r[1]);
        close_stat(got.min_expected, f(&r[5]), &r[1]);
    }
    for r in rows("ggof") {
        let (par, o, e) = gof_args(&r[1]);
        let got = g_test_gof::<f64>(&o, &e, par).unwrap();
        close_stat(got.statistic, f(&r[2]), &r[1]);
        close_p(got.p_value, f(&r[4]), &r[1]);
    }
}

#[test]
fn mcnemar_matches_reference() {
    for r in rows("mcnemar") {
        let a = counts(&r[1]);
        let got = mcnemar::<f64>(a[0], a[1], a[2] == 1).unwrap();
        close_stat(got.statistic, f(&r[2]), &r[1]);
        let tol = if a[0] + a[1] > 1000 { 1e-10 } else { 1e-12 };
        assert!(
            (got.p_value - f(&r[4])).abs() <= tol * f(&r[4]) + 1e-300,
            "{}",
            r[1]
        );
    }
}

#[test]
fn mcnemar_exact_extreme_is_a_power_of_two() {
    for n in 1..=60_u64 {
        let p = mcnemar::<f64>(0, n, true).unwrap().p_value;
        let want = if n == 1 {
            1.0
        } else {
            0.5_f64.powi(i32::try_from(n).unwrap() - 1)
        };
        assert_eq!(p, want, "n = {n}");
    }
}

#[test]
fn transpose_agrees_and_independence_is_exact() {
    let t = [3_u64, 9, 14, 20, 7, 31];
    let tt = [3_u64, 20, 9, 7, 14, 31];
    let a = chi_square_independence::<f64>(&t, 2, 3, false).unwrap();
    let b = chi_square_independence::<f64>(&tt, 3, 2, false).unwrap();
    assert!((a.statistic - b.statistic).abs() <= 1e-13 * a.statistic);
    let z = chi_square_independence::<f64>(&[2, 4, 6, 4, 8, 12], 2, 3, false).unwrap();
    assert_eq!((z.statistic, z.p_value), (0.0, 1.0));
    let g = g_test_independence::<f64>(&[2, 4, 6, 4, 8, 12], 2, 3).unwrap();
    assert_eq!((g.statistic, g.p_value), (0.0, 1.0));
}

#[test]
fn g_and_chi_square_agree_for_large_expected() {
    let t = [510_u64, 500, 490, 520];
    let c = chi_square_independence::<f64>(&t, 2, 2, false).unwrap();
    let g = g_test_independence::<f64>(&t, 2, 2).unwrap();
    assert!(c.min_expected > 50.0 && c.statistic < c.df);
    assert!((g.statistic - c.statistic).abs() <= 0.05 * c.statistic);
}

#[test]
fn uniform_is_gof_with_equal_expected() {
    let o = [12_u64, 8, 9, 11];
    let u = chi_square_gof_uniform::<f64>(&o).unwrap();
    let g = chi_square_gof::<f64>(&o, &[10.0; 4], 0).unwrap();
    assert_eq!(u, g);
}

#[test]
fn f32_stays_close() {
    let a = chi_square_independence::<f32>(&[10, 20, 30, 40], 2, 2, false).unwrap();
    assert!((f64::from(a.statistic) - 50.0 / 63.0).abs() < 1e-6);
    let p = mcnemar::<f32>(3, 12, true).unwrap().p_value;
    assert!((f64::from(p) - mcnemar::<f64>(3, 12, true).unwrap().p_value).abs() < 1e-6);
}

fn bad(e: &Result<impl Sized, Error>, name: &str) {
    match e {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(*n, name),
        Err(other) => panic!("wrong error {other:?}, wanted {name}"),
        Ok(_) => panic!("no error, wanted {name}"),
    }
}

#[test]
fn invalid_inputs_are_errors() {
    bad(&chi_square_gof::<f64>(&[5, 5], &[0.0, 10.0], 0), "expected");
    bad(
        &chi_square_gof::<f64>(&[5, 5], &[-1.0, 11.0], 0),
        "expected",
    );
    bad(&chi_square_gof::<f64>(&[5, 5], &[5.0, 6.0], 0), "expected");
    bad(&chi_square_gof::<f64>(&[5, 5], &[5.0], 0), "expected");
    bad(
        &chi_square_gof::<f64>(&[5, 5, 5], &[5.0, 5.0, 5.0], 2),
        "estimated_parameters",
    );
    bad(
        &g_test_gof::<f64>(&[5, 5], &[5.0, 5.0], 1),
        "estimated_parameters",
    );
    bad(&chi_square_gof_uniform::<f64>(&[5]), "observed");
    bad(&chi_square_gof_uniform::<f64>(&[0, 0]), "observed");
    bad(
        &chi_square_independence::<f64>(&[1, 2, 3], 2, 2, false),
        "table",
    );
    bad(
        &chi_square_independence::<f64>(&[0, 0, 3, 4], 2, 2, false),
        "table",
    );
    bad(
        &chi_square_independence::<f64>(&[0, 2, 0, 4], 2, 2, false),
        "table",
    );
    bad(
        &chi_square_independence::<f64>(&[1, 2, 3, 4, 5, 6], 2, 3, true),
        "yates",
    );
    bad(
        &chi_square_independence::<f64>(&[1, 2, 3], 1, 3, false),
        "rows",
    );
    bad(
        &chi_square_independence::<f64>(&[1, 2, 3], 3, 1, false),
        "cols",
    );
    bad(&g_test_independence::<f64>(&[0, 0, 0, 0], 2, 2), "table");
    bad(&cramers_v::<f64>(&[1, 2, 3, 4], 2, 3), "table");
    bad(
        &expected_counts::<f64>(&[1, 2, 3, 4], 2, 2, &mut [0.0; 3]),
        "out",
    );
    bad(&mcnemar::<f64>(0, 0, true), "b");
    bad(&mcnemar::<f64>(0, 0, false), "b");
    assert!(matches!(
        phi_coefficient::<f64>(0, 0, 3, 4),
        Err(Error::NoValue { .. })
    ));
}
