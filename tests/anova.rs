//! Tests of `anova`: one-way analysis of variance and the Kruskal-Wallis test.
//! Reference values come from `tools/oracle/gen_anova.py` (`tests/fixtures/anova.tsv`: exact
//! fractions, mpmath tails) and from the handbook example of the work packet.

use ricemath_descriptive_stats::{
    Error, anova_one_way, anova_one_way_from_summary, kruskal_wallis,
};

fn rows(kind: &str) -> Vec<Vec<String>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/anova.tsv");
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|r| r.first().map(String::as_str) == Some(kind))
        .collect()
}

fn parse(text: &str) -> Vec<Vec<f64>> {
    text.split(';')
        .map(|g| g.split(',').map(|v| v.parse().unwrap()).collect())
        .collect()
}

fn close(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol * want.abs()
}

fn num(s: &str) -> f64 {
    s.parse().unwrap()
}

#[test]
fn anova_matches_the_generator() {
    let all = rows("anova_one_way");
    assert!(all.len() >= 30);
    for r in &all {
        let data = parse(&r[1]);
        let groups: Vec<&[f64]> = data.iter().map(Vec::as_slice).collect();
        let got = anova_one_way(&groups).unwrap();
        assert!(close(got.ss_between, num(&r[2]), 1e-11), "ssb {r:?}");
        assert!(close(got.ss_within, num(&r[3]), 1e-11), "ssw {r:?}");
        assert!(close(got.f, num(&r[4]), 1e-11), "f {r:?}");
        assert!(
            close(got.p_value, num(&r[5]), 1e-9),
            "p {} {}",
            got.p_value,
            r[5]
        );
    }
}

#[test]
fn summary_form_agrees_with_the_raw_form() {
    for r in rows("anova_one_way").iter().take(12) {
        let data = parse(&r[1]);
        let groups: Vec<&[f64]> = data.iter().map(Vec::as_slice).collect();
        let raw = anova_one_way(&groups).unwrap();
        let n: Vec<usize> = data.iter().map(Vec::len).collect();
        let mean: Vec<f64> = data
            .iter()
            .map(|g| g.iter().sum::<f64>() / cnt(g.len()))
            .collect();
        let sd: Vec<f64> = data
            .iter()
            .zip(&mean)
            .map(|(g, m)| {
                let ss: f64 = g.iter().map(|y| (y - m) * (y - m)).sum();
                (ss / cnt((g.len() - 1).max(1))).sqrt()
            })
            .collect();
        let s = anova_one_way_from_summary(&n, &mean, &sd).unwrap();
        // Single-value groups carry no sd (0 here), as in the raw form.
        assert!(close(s.f, raw.f, 1e-6), "{} {}", s.f, raw.f);
        assert!(close(s.p_value, raw.p_value, 1e-5) || (s.p_value - raw.p_value).abs() < 1e-12);
    }
}

#[test]
fn summary_rows_match_the_generator() {
    let all = rows("anova_one_way_from_summary");
    assert!(all.len() >= 15);
    for r in &all {
        let parts: Vec<&str> = r[1].split(';').collect();
        let n: Vec<usize> = parts[0].split(',').map(|v| v.parse().unwrap()).collect();
        let list = |s: &str| s.split(',').map(num).collect::<Vec<f64>>();
        let got = anova_one_way_from_summary(&n, &list(parts[1]), &list(parts[2])).unwrap();
        assert!(close(got.ss_between, num(&r[2]), 1e-11), "ssb {r:?}");
        assert!(close(got.ss_within, num(&r[3]), 1e-11), "ssw {r:?}");
        assert!(close(got.f, num(&r[4]), 1e-11), "f {r:?}");
        assert!(close(got.p_value, num(&r[5]), 1e-9), "p {r:?}");
    }
}

#[test]
fn handbook_example_of_the_work_packet() {
    let (a, b, c) = (
        [6.9, 5.4, 5.8, 4.6, 4.0],
        [8.3, 6.8, 7.8, 9.2, 6.5],
        [8.0, 10.5, 8.1, 6.9, 9.3],
    );
    let r = anova_one_way(&[&a[..], &b, &c]).unwrap();
    assert!(close(r.ss_between, 27.897_333_333_333, 1e-11));
    assert!(close(r.ss_within, 17.452, 1e-11));
    assert!(close(r.f, 9.591_107_036_442_809, 1e-11));
    assert!((r.p_value - 0.00325).abs() < 5e-6);
    assert_eq!((r.df_between, r.df_within), (2.0, 12.0));
    assert!(close(r.eta_squared, r.ss_between / r.ss_total, 1e-14));
}

#[test]
fn anova_errors() {
    let g = [1.0_f64, 2.0, 3.0];
    let bad = |e: Result<_, Error>, name: &str| match e {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        other => panic!("{other:?}"),
    };
    bad(anova_one_way(&[&g[..]]).map(|_| ()), "groups");
    bad(anova_one_way(&[&g[..], &[]]).map(|_| ()), "groups");
    bad(anova_one_way(&[&g[..], &[f64::NAN]]).map(|_| ()), "groups");
    bad(
        anova_one_way(&[&[1.0_f64][..], &[2.0]]).map(|_| ()),
        "groups",
    );
    bad(
        anova_one_way_from_summary(&[3_usize], &[1.0_f64], &[1.0]).map(|_| ()),
        "n",
    );
    bad(
        anova_one_way_from_summary(&[3_usize, 0], &[1.0_f64, 2.0], &[1.0, 1.0]).map(|_| ()),
        "n",
    );
    bad(
        anova_one_way_from_summary(&[1_usize, 1], &[1.0_f64, 2.0], &[1.0, 1.0]).map(|_| ()),
        "n",
    );
    bad(
        anova_one_way_from_summary(&[3_usize, 3], &[1.0_f64], &[1.0, 1.0]).map(|_| ()),
        "mean",
    );
    bad(
        anova_one_way_from_summary(&[3_usize, 3], &[1.0_f64, 2.0], &[1.0, -1.0]).map(|_| ()),
        "sd",
    );
    assert!(matches!(
        anova_one_way(&[&[2.0_f64, 2.0][..], &[2.0, 2.0]]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn zero_within_variance_gives_infinite_f() {
    let r = anova_one_way(&[&[1.0_f64, 1.0][..], &[2.0, 2.0]]).unwrap();
    assert_eq!(r.f, f64::INFINITY);
    assert_eq!(r.p_value, 0.0);
    assert_eq!(r.ss_within, 0.0);
}

#[test]
fn anova_in_f32() {
    let r = anova_one_way(&[&[1.0_f32, 2.0, 3.0][..], &[2.0, 3.0, 4.0], &[7.0, 8.0, 9.0]]).unwrap();
    let d = anova_one_way(&[&[1.0_f64, 2.0, 3.0][..], &[2.0, 3.0, 4.0], &[7.0, 8.0, 9.0]]).unwrap();
    assert!(close(f64::from(r.f), d.f, 1e-6));
    assert!(close(f64::from(r.p_value), d.p_value, 1e-5));
}

#[test]
fn kruskal_matches_the_generator() {
    let all = rows("kruskal_wallis");
    assert!(all.len() >= 30);
    for r in &all {
        let data = parse(&r[1]);
        let groups: Vec<&[f64]> = data.iter().map(Vec::as_slice).collect();
        let n: usize = data.iter().map(Vec::len).sum();
        let got = kruskal_wallis(&groups, &mut vec![0.0; 2 * n], &mut vec![0; n]).unwrap();
        assert!(
            close(got.h, num(&r[2]), 1e-11) || got.h == 0.0,
            "h {r:?} {}",
            got.h
        );
        assert!(close(got.tie_correction, num(&r[3]), 1e-11), "corr {r:?}");
        assert!(
            close(got.p_value, num(&r[4]), 1e-9) || (got.p_value - num(&r[4])).abs() < 1e-14,
            "p {} {}",
            got.p_value,
            r[4]
        );
        assert_eq!(got.df, cnt(groups.len() - 1));
    }
}

#[test]
fn kruskal_without_ties_and_errors() {
    let g: [&[f64]; 3] = [&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0], &[7.0, 8.0, 9.0]];
    let r = kruskal_wallis(&g, &mut [0.0; 18], &mut [0; 9]).unwrap();
    assert_eq!(r.h, 7.2);
    assert_eq!(r.tie_correction, 1.0);
    let short = kruskal_wallis(&g, &mut [0.0; 17], &mut [0; 9]);
    assert!(matches!(
        short,
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    let short = kruskal_wallis(&g, &mut [0.0; 18], &mut [0; 8]);
    assert!(matches!(
        short,
        Err(Error::InvalidInput { name: "order", .. })
    ));
    let one: [&[f64]; 1] = [&[1.0, 2.0]];
    assert!(matches!(
        kruskal_wallis(&one, &mut [0.0; 4], &mut [0; 2]),
        Err(Error::InvalidInput { name: "groups", .. })
    ));
    let empty: [&[f64]; 2] = [&[1.0, 2.0], &[]];
    assert!(kruskal_wallis(&empty, &mut [0.0; 4], &mut [0; 2]).is_err());
    let nan: [&[f64]; 2] = [&[1.0, f64::NAN], &[2.0]];
    assert!(kruskal_wallis(&nan, &mut [0.0; 6], &mut [0; 3]).is_err());
    let same: [&[f64]; 2] = [&[3.0, 3.0], &[3.0]];
    assert!(matches!(
        kruskal_wallis(&same, &mut [0.0; 6], &mut [0; 3]),
        Err(Error::NoValue { .. })
    ));
}

fn cnt(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}
