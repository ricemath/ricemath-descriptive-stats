//! Tests of `ecdf_tests`: Kolmogorov-Smirnov, Kuiper and Anderson-Darling.
//! Reference values come from `tools/oracle/gen_ecdf_tests.py` (`tests/fixtures/ecdf_tests.tsv`)
//! or from brute-force enumeration inside this file; none is typed by hand.

use ricemath_descriptive_stats::Method;
use ricemath_descriptive_stats::ecdf_tests::{
    anderson_darling_k_sample, anderson_darling_one_sample, anderson_darling_sf,
    anderson_darling_sf_at, kolmogorov_exact_sf, kolmogorov_sf, ks_one_sample,
    ks_one_sample_work_len, ks_two_sample, kuiper_one_sample, kuiper_sf, kuiper_two_sample,
};

fn fixture_rows(kind: &str) -> Vec<Vec<String>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/ecdf_tests.tsv");
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|r| r.first().map(String::as_str) == Some(kind))
        .collect()
}

fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn frac(s: &str) -> f64 {
    let (a, b) = s.split_once('/').unwrap();
    a.parse::<f64>().unwrap() / b.parse::<f64>().unwrap()
}

#[test]
fn kolmogorov_and_kuiper_forms_agree() {
    // Direct sums of both forms, with many terms, against the function that picks one form.
    for i in 0..=16 {
        let x = 0.7 + 0.05 * f64::from(i);
        let x2 = x * x;
        let alt: f64 = (1..60_u32)
            .map(|k| {
                let j = f64::from(k);
                (if k % 2 == 1 { 2.0 } else { -2.0 }) * (-2.0 * j * j * x2).exp()
            })
            .sum();
        let pi = core::f64::consts::PI;
        let small: f64 = 1.0
            - (2.0 * pi).sqrt() / x
                * (1..60)
                    .map(|j| {
                        let o = 2.0 * f64::from(j) - 1.0;
                        (-o * o * pi * pi / (8.0 * x2)).exp()
                    })
                    .sum::<f64>();
        assert!((alt - small).abs() < 1e-12, "kolmogorov forms at {x}");
        assert!((kolmogorov_sf(x).unwrap() - alt).abs() < 1e-12);
        let ka: f64 = (1..60)
            .map(|j| {
                let j = f64::from(j);
                2.0 * (4.0 * j * j * x2 - 1.0) * (-2.0 * j * j * x2).exp()
            })
            .sum();
        let ks: f64 = 1.0
            - (2.0 * pi).sqrt() * pi * pi / (x2 * x)
                * (1..60)
                    .map(|j| {
                        let j = f64::from(j);
                        j * j * (-pi * pi * j * j / (2.0 * x2)).exp()
                    })
                    .sum::<f64>();
        assert!((ka - ks).abs() < 1e-12, "kuiper forms at {x}");
        assert!((kuiper_sf(x).unwrap() - ka).abs() < 1e-12);
    }
    assert_eq!(kolmogorov_sf(0.0_f64).unwrap(), 1.0);
    assert_eq!(kolmogorov_sf(1e-3_f64).unwrap(), 1.0);
    assert_eq!(kuiper_sf(0.0_f64).unwrap(), 1.0);
    assert_eq!(kuiper_sf(1e-3_f64).unwrap(), 1.0);
    assert!(kolmogorov_sf(-1.0_f64).is_err());
    assert!(kuiper_sf(f64::NAN).is_err());
}

#[test]
fn ks_exact_one_value_is_linear() {
    for v in [0.0_f64, 0.1, 0.5, 0.8, 1.0] {
        let r = ks_one_sample(&mut [v], Method::Exact, &mut [0.0; 3]).unwrap();
        let d = v.max(1.0 - v);
        assert_eq!(r.statistic, d);
        assert!((r.p_value - (2.0 - 2.0 * d).max(0.0)).abs() < 1e-14, "{v}");
    }
}

#[test]
fn ks_exact_matches_volume_fixture() {
    let rows = fixture_rows("ks_volume");
    assert!(rows.len() >= 10);
    for r in rows {
        let n: usize = r[1].parse().unwrap();
        let d = frac(&r[2]);
        let want: f64 = r[3].parse().unwrap();
        let mut scratch = vec![0.0_f64; ks_one_sample_work_len(n)];
        let p = kolmogorov_exact_sf(n, d, &mut scratch).unwrap();
        assert!(
            (1.0 - p - want).abs() < 1e-12,
            "n={n} d={d}: {} vs {want}",
            1.0 - p
        );
    }
}

#[test]
fn ks_exact_and_limit_are_close_for_large_n() {
    let n = 1000_usize;
    let mut u: Vec<f64> = (0..n)
        .map(|i| (num(i) + 0.5) / 1000.0 + 0.012 * (num(i) * 0.37).sin())
        .map(|v| v.clamp(0.0, 1.0))
        .collect();
    let mut scratch = vec![0.0_f64; 3 * 99 * 99];
    let e = ks_one_sample(&mut u.clone(), Method::Exact, &mut scratch).unwrap();
    let a = ks_one_sample(&mut u, Method::Asymptotic, &mut []).unwrap();
    assert_eq!(e.statistic, a.statistic);
    assert!(
        (e.p_value - a.p_value).abs() < 5e-3,
        "{} {}",
        e.p_value,
        a.p_value
    );
    // Too short a scratch is an error; D >= 1 gives 0.
    assert!(ks_one_sample(&mut u, Method::Exact, &mut [0.0; 3]).is_err());
    let z = ks_one_sample(&mut [0.0_f64, 0.0], Method::Exact, &mut [0.0; 27]);
    assert_eq!(z.unwrap().p_value, 0.0);
}

fn orders(m: usize, n: usize, f: &mut dyn FnMut(&[bool])) {
    let total = m + n;
    for mask in 0_u32..(1 << total) {
        if usize::try_from(mask.count_ones()).unwrap() == m {
            let v: Vec<bool> = (0..total).map(|i| mask >> i & 1 == 1).collect();
            f(&v);
        }
    }
}

fn c_of(order: &[bool], m: usize, n: usize) -> usize {
    let (mut i, mut j, mut c) = (0_usize, 0_usize, 0_usize);
    for &is_x in order {
        if is_x {
            i += 1;
        } else {
            j += 1;
        }
        c = c.max((i * n).abs_diff(j * m));
    }
    c
}

#[test]
fn ks_two_sample_exact_matches_enumeration() {
    for m in 1..=6_usize {
        for n in 1..=6_usize {
            let x: Vec<f64> = (0..m).map(|i| num(i) * 2.0 + 0.5).collect();
            let y: Vec<f64> = (0..n).map(|i| num(i) * 3.0 + 1.0).collect();
            // Several interleavings: the observed order is the pooled order of x and y.
            let mut scratch = vec![0.0_f64; m + n + m.max(n) + 1];
            let r = ks_two_sample(&x, &y, Method::Exact, &mut scratch).unwrap();
            let mut pooled: Vec<(f64, bool)> = x
                .iter()
                .map(|&v| (v, true))
                .chain(y.iter().map(|&v| (v, false)))
                .collect();
            pooled.sort_by(|a, b| a.0.total_cmp(&b.0));
            let obs: Vec<bool> = pooled.iter().map(|p| p.1).collect();
            let c = c_of(&obs, m, n);
            let (mut hit, mut all) = (0_u32, 0_u32);
            orders(m, n, &mut |o| {
                all += 1;
                if c_of(o, m, n) >= c {
                    hit += 1;
                }
            });
            assert!((r.statistic - num(c) / num(m * n)).abs() < 1e-15);
            assert!(
                (r.p_value - f64::from(hit) / f64::from(all)).abs() < 1e-14,
                "m={m} n={n}"
            );
            let s = ks_two_sample(&y, &x, Method::Exact, &mut scratch).unwrap();
            assert_eq!(s.statistic, r.statistic);
            assert!((s.p_value - r.p_value).abs() < 1e-14);
        }
    }
}

#[test]
fn two_sample_tests_ignore_increasing_changes_and_follow_ties() {
    let x = [0.3_f64, 1.1, 1.1, 2.5, 4.0];
    let y = [0.2_f64, 1.1, 3.0, 3.5, 5.0, 6.0];
    let tx: Vec<f64> = x.iter().map(|v| (v * 0.7 + 1.0).exp()).collect();
    let ty: Vec<f64> = y.iter().map(|v| (v * 0.7 + 1.0).exp()).collect();
    let mut s = [0.0_f64; 11];
    let a = ks_two_sample(&x, &y, Method::Asymptotic, &mut s).unwrap();
    let b = ks_two_sample(&tx, &ty, Method::Asymptotic, &mut s).unwrap();
    assert_eq!(a, b);
    let ka = kuiper_two_sample(&x, &y, &mut s).unwrap();
    let kb = kuiper_two_sample(&tx, &ty, &mut s).unwrap();
    assert_eq!(ka, kb);
    let kc = kuiper_two_sample(&y, &x, &mut s).unwrap();
    assert_eq!(ka.statistic, kc.statistic);
    // Direct evaluation at every value (ties are counted whole).
    let mut d = 0.0_f64;
    let (mut up, mut down) = (0.0_f64, 0.0_f64);
    for &t in x.iter().chain(&y) {
        let f = num(x.iter().filter(|&&v| v <= t).count()) / 5.0;
        let g = num(y.iter().filter(|&&v| v <= t).count()) / 6.0;
        d = d.max((f - g).abs());
        up = up.max(f - g);
        down = down.max(g - f);
    }
    assert!((a.statistic - d).abs() < 1e-15);
    assert!((ka.statistic - (up + down)).abs() < 1e-15);
    // The exact method refuses pooled ties.
    assert!(ks_two_sample(&x, &y, Method::Exact, &mut [0.0; 30]).is_err());
}

#[test]
fn kuiper_one_sample_is_phase_invariant() {
    let base = [0.05_f64, 0.2, 0.31, 0.6, 0.62, 0.9];
    let v0 = kuiper_one_sample(&mut base.clone()).unwrap();
    for shift in [0.125_f64, 0.5, 0.77] {
        let mut u: Vec<f64> = base.iter().map(|v| (v + shift) % 1.0).collect();
        let v = kuiper_one_sample(&mut u).unwrap();
        assert!((v.statistic - v0.statistic).abs() < 1e-14);
        assert!((v.p_value - v0.p_value).abs() < 1e-12);
    }
}

#[test]
fn anderson_darling_sf_matches_oracle_and_contour_is_free() {
    let rows = fixture_rows("ad_sf");
    assert!(rows.len() >= 8);
    for r in rows {
        let copies: usize = r[1].parse().unwrap();
        let x: f64 = r[2].parse().unwrap();
        let want: f64 = r[3].parse().unwrap();
        let got = anderson_darling_sf(x, copies).unwrap();
        assert!(
            (got - want).abs() < 1e-8,
            "copies={copies} x={x}: {got} vs {want}"
        );
        let a = anderson_darling_sf_at(x, copies, 0.5).unwrap();
        let b = anderson_darling_sf_at(x, copies, 0.8).unwrap();
        assert!((a - b).abs() < 1e-9, "c agreement at {x}: {a} {b}");
    }
    assert_eq!(anderson_darling_sf(0.0_f64, 1).unwrap(), 1.0);
    assert_eq!(anderson_darling_sf(-2.0_f64, 3).unwrap(), 1.0);
    assert!(anderson_darling_sf(1.0_f64, 0).is_err());
    assert!(anderson_darling_sf(f64::NAN, 1).is_err());
    let tail = anderson_darling_sf(30.0_f64, 1).unwrap();
    assert!(tail > 0.0 && tail < 1e-10);
    let other = anderson_darling_sf_at(30.0_f64, 1, 0.6).unwrap();
    assert!((tail / other - 1.0).abs() < 1e-6, "{tail} {other}");
}

#[test]
fn anderson_darling_one_sample_basic() {
    let r = anderson_darling_one_sample(&mut [0.9_f64, 0.1, 0.5, 0.3, 0.7]).unwrap();
    assert!(r.statistic > 0.0 && r.p_value > 0.0 && r.p_value < 1.0);
    assert!(anderson_darling_one_sample(&mut [0.0_f64, 0.5]).is_err());
    assert!(anderson_darling_one_sample::<f64>(&mut []).is_err());
}

fn rec(
    v: usize,
    n: usize,
    left: &mut Vec<usize>,
    label: &mut Vec<usize>,
    f: &mut dyn FnMut(&[usize]),
) {
    if v == n {
        f(label);
        return;
    }
    for s in 0..left.len() {
        if left[s] > 0 {
            left[s] -= 1;
            label.push(s);
            rec(v + 1, n, left, label, f);
            label.pop();
            left[s] += 1;
        }
    }
}

fn divisions(sizes: &[usize], f: &mut dyn FnMut(&[f64])) {
    // Assign the values 1..=N to the samples in every way; call f with the data in sample order.
    let n: usize = sizes.iter().sum();
    let mut left = sizes.to_vec();
    rec(0, n, &mut left, &mut Vec::new(), &mut |label| {
        let mut data = Vec::new();
        for s in 0..sizes.len() {
            for (v, &l) in label.iter().enumerate() {
                if l == s {
                    data.push(num(v) + 1.0);
                }
            }
        }
        f(&data);
    });
}

#[test]
fn anderson_darling_k_sample_moments_match_enumeration() {
    for sizes in [vec![3_usize, 3], vec![2, 4], vec![2, 2, 3], vec![1, 2, 3]] {
        let n: usize = sizes.iter().sum();
        let (mut count, mut sum, mut sq) = (0.0_f64, 0.0_f64, 0.0_f64);
        let (mut mean, mut var) = (0.0, 0.0);
        divisions(&sizes, &mut |d| {
            let mut scratch = vec![0.0_f64; 2 * n];
            let r = anderson_darling_k_sample(d, &sizes, &mut scratch).unwrap();
            count += 1.0;
            sum += r.statistic;
            sq += r.statistic * r.statistic;
            mean = r.mean;
            var = r.variance;
        });
        let m = sum / count;
        let v = sq / count - m * m;
        assert!((m - mean).abs() < 1e-12, "{sizes:?} mean");
        assert!((v - var).abs() < 1e-12, "{sizes:?} variance {v} vs {var}");
    }
}

#[test]
fn anderson_darling_k_sample_order_and_errors() {
    let data = [1.0_f64, 5.0, 2.0, 6.0, 3.0, 4.0];
    let mut s = [0.0_f64; 12];
    let a = anderson_darling_k_sample(&data, &[2, 4], &mut s).unwrap();
    let swapped = [2.0_f64, 6.0, 3.0, 4.0, 1.0, 5.0];
    let b = anderson_darling_k_sample(&swapped, &[4, 2], &mut s);
    let b = b.unwrap();
    assert!((a.statistic - b.statistic).abs() < 1e-12);
    let swapped = [3.0_f64, 4.0, 2.0, 6.0, 1.0, 5.0];
    let b = anderson_darling_k_sample(&swapped, &[2, 4], &mut s).unwrap();
    assert!(b.p_value > 0.0 && b.p_value <= 1.0);
    assert!(anderson_darling_k_sample(&data, &[6], &mut s).is_err());
    assert!(anderson_darling_k_sample(&data, &[3, 4], &mut s).is_err());
    assert!(anderson_darling_k_sample(&data, &[0, 6], &mut s).is_err());
    assert!(anderson_darling_k_sample(&data, &[2, 4], &mut s[..11]).is_err());
    assert!(anderson_darling_k_sample(&[1.0_f64; 6], &[3, 3], &mut s).is_err());
    assert!(anderson_darling_k_sample(&data[..3], &[1, 2], &mut s).is_err());
}

#[test]
fn anderson_darling_k_sample_approximation_error_is_small() {
    // Largest difference between the approximate p-value and the enumerated one (every 8th
    // division for three samples, to keep the run short).
    for sizes in [vec![5_usize, 5], vec![4, 4, 4]] {
        let n: usize = sizes.iter().sum();
        let mut stats: Vec<(f64, f64)> = Vec::new();
        let mut all_stats: Vec<f64> = Vec::new();
        let mut seen: Vec<f64> = Vec::new();
        let stride = if sizes.len() == 3 { 8 } else { 1 };
        let mut index = 0_usize;
        divisions(&sizes, &mut |d| {
            index += 1;
            if index % stride != 0 {
                return;
            }
            let mut scratch = vec![0.0_f64; 2 * n];
            // The statistic alone is cheap; the p-value is found once per distinct statistic.
            let k = anderson_darling_k_sample(d, &sizes, &mut scratch).unwrap();
            all_stats.push(k.statistic);
            if !seen.iter().any(|s| (s - k.statistic).abs() < 1e-12) {
                seen.push(k.statistic);
                stats.push((k.statistic, k.p_value));
            }
        });
        let total = num(all_stats.len());
        let mut worst = 0.0_f64;
        stats.sort_by(|a, b| a.0.total_cmp(&b.0));
        stats.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
        let all: Vec<f64> = all_stats.clone();
        for &(a, p) in &stats {
            let exact = num(all.iter().filter(|&&s| s >= a - 1e-12).count()) / total;
            worst = worst.max((exact - p).abs());
        }
        println!("ad k-sample {sizes:?}: largest |p - enumerated p| = {worst}");
        assert!(worst < 0.1);
    }
}

#[test]
fn invalid_inputs_are_errors() {
    assert!(ks_one_sample::<f64>(&mut [], Method::Asymptotic, &mut []).is_err());
    assert!(ks_one_sample(&mut [1.5_f64], Method::Asymptotic, &mut []).is_err());
    assert!(kuiper_one_sample(&mut [f64::NAN]).is_err());
    assert!(ks_two_sample(&[], &[1.0_f64], Method::Asymptotic, &mut [0.0; 3]).is_err());
    assert!(ks_two_sample(&[1.0_f64], &[2.0], Method::Asymptotic, &mut [0.0; 1]).is_err());
    assert!(kuiper_two_sample(&[1.0_f64], &[f64::INFINITY], &mut [0.0; 2]).is_err());
    assert!(kolmogorov_exact_sf(0, 0.5_f64, &mut [0.0; 3]).is_err());
    assert!(kolmogorov_exact_sf(2, -0.5_f64, &mut [0.0; 12]).is_err());
    let big: Vec<f64> = (0..100).map(f64::from).collect();
    let other: Vec<f64> = (0..100).map(|v| f64::from(v) + 0.5).collect();
    assert!(ks_two_sample(&big, &other, Method::Exact, &mut vec![0.0; 400]).is_err());
}

#[test]
fn anderson_darling_tail_is_a_probability_and_independent_of_c() {
    // Inputs from the trial: each accepted c agrees, or the call is InvalidInput "c".
    for &(x, copies) in &[
        (0.49_f64, 1_usize),
        (2.0, 1),
        (30.0, 1),
        (0.49, 24),
        (2.0, 24),
        (30.0, 24),
    ] {
        let mut accepted: Vec<f64> = Vec::new();
        for &c in &[1e-8, 1e-3, 0.01, 0.05, 0.1, 0.2, 0.5, 0.9] {
            match anderson_darling_sf_at(x, copies, c) {
                Ok(v) => {
                    assert!((0.0..=1.0).contains(&v), "x={x} copies={copies} c={c}: {v}");
                    accepted.push(v);
                }
                Err(e) => assert!(format!("{e:?}").contains("\"c\""), "{e:?}"),
            }
        }
        assert!(!accepted.is_empty(), "x={x} copies={copies}: no c accepted");
        let first = accepted[0];
        let tol = 1e-8_f64.max(1e-5 * first);
        for v in &accepted {
            assert!(
                (v - first).abs() < tol,
                "x={x} copies={copies}: {v} vs {first}"
            );
        }
    }
    // c near the pole at 0 and c near 1 with many copies are refused, not wrong.
    assert!(anderson_darling_sf_at(0.49_f64, 24, 1e-8).is_err());
    assert!(anderson_darling_sf_at(2.0_f64, 24, 0.9).is_err());
    // The public tail is a probability for every copies and x, and agrees with a small c.
    for &copies in &[1_usize, 2, 5, 24, 100, 1000] {
        for &x in &[
            0.01, 0.1, 0.49, 1.0, 2.0, 5.0, 10.0, 30.0, 100.0, 300.0, 700.0,
        ] {
            let p: f64 = anderson_darling_sf(x, copies).unwrap();
            assert!((0.0..=1.0).contains(&p), "copies={copies} x={x}: {p}");
            if let Ok(q) = anderson_darling_sf_at(x, copies, 0.05) {
                assert!(
                    (p - q).abs() < 1e-8 + 1e-5 * p,
                    "copies={copies} x={x}: {p} vs {q}"
                );
            }
        }
    }
    // f32 form.
    assert!(anderson_darling_sf_at(2.0_f32, 24, 0.9).is_err());
    let p32 = anderson_darling_sf(30.0_f32, 24).unwrap();
    assert!((p32 - 0.064_594_36).abs() < 1e-5, "{p32}");
}
