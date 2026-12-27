//! Numeric checks of the formulas printed in the cited places (NIST/SEMATECH e-Handbook sections
//! named in `docs/bibliography/functions.toml`). Each test uses one small input and computes the
//! expected value from the printed formula in plain `f64` code that shares nothing with the crate.

use ricemath_descriptive_stats::autocorr::ljung_box;
use ricemath_descriptive_stats::ecdf_tests::{
    anderson_darling_one_sample, ks_one_sample, ks_one_sample_work_len,
};
use ricemath_descriptive_stats::regression::linear_fit;
use ricemath_descriptive_stats::variance_tests::Centre;
use ricemath_descriptive_stats::{
    Alternative, Bias, Censoring, Method, bartlett, cohen_d, hedges_g, kaplan_meier,
    kruskal_wallis, kurtosis, levene, mann_whitney, skewness,
};

fn num(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / num(v.len())
}

fn var(v: &[f64]) -> f64 {
    let m = mean(v);
    v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (num(v.len()) - 1.0)
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
}

const G: [&[f64]; 3] = [
    &[2.0, 4.0, 5.0, 9.0],
    &[1.0, 3.0, 8.0, 10.0, 13.0],
    &[6.0, 7.0, 12.0],
];

#[test]
fn bartlett_matches_handbook_1_3_5_7() {
    let k = num(G.len());
    let n: f64 = G.iter().map(|g| num(g.len())).sum();
    let sp2 = G.iter().map(|g| (num(g.len()) - 1.0) * var(g)).sum::<f64>() / (n - k);
    let top = (n - k) * sp2.ln()
        - G.iter()
            .map(|g| (num(g.len()) - 1.0) * var(g).ln())
            .sum::<f64>();
    let c = 1.0
        + (G.iter().map(|g| 1.0 / (num(g.len()) - 1.0)).sum::<f64>() - 1.0 / (n - k))
            / (3.0 * (k - 1.0));
    let r = bartlett(&G).unwrap();
    close(r.statistic, top / c, 1e-12);
    close(r.df, k - 1.0, 0.0);
}

#[test]
fn levene_mean_matches_handbook_1_3_5_10() {
    let k = num(G.len());
    let n: f64 = G.iter().map(|g| num(g.len())).sum();
    let z: Vec<Vec<f64>> = G
        .iter()
        .map(|g| g.iter().map(|y| (y - mean(g)).abs()).collect())
        .collect();
    let all: Vec<f64> = z.iter().flatten().copied().collect();
    let zb = mean(&all);
    let between: f64 = z
        .iter()
        .map(|zi| num(zi.len()) * (mean(zi) - zb).powi(2))
        .sum();
    let within: f64 = z
        .iter()
        .map(|zi| zi.iter().map(|v| (v - mean(zi)).powi(2)).sum::<f64>())
        .sum();
    let mut work = [0.0_f64; 12];
    let r = levene(&G, Centre::Mean, &mut work).unwrap();
    close(r.statistic, (n - k) / (k - 1.0) * between / within, 1e-12);
}

#[test]
fn skewness_kurtosis_match_handbook_1_3_5_11() {
    let y = [2.0_f64, 3.0, 5.0, 9.0, 10.0, 17.0];
    let n = num(y.len());
    let m = mean(&y);
    let s = ((y.iter().map(|v| (v - m).powi(2)).sum::<f64>()) / n).sqrt();
    let g1 = (y.iter().map(|v| (v - m).powi(3)).sum::<f64>() / n) / s.powi(3);
    let k = (y.iter().map(|v| (v - m).powi(4)).sum::<f64>() / n) / s.powi(4);
    close(skewness(&y, Bias::Biased).unwrap(), g1, 1e-12);
    close(kurtosis(&y, Bias::Biased).unwrap(), k - 3.0, 1e-12);
    close(
        skewness(&y, Bias::Corrected).unwrap(),
        (n * (n - 1.0)).sqrt() / (n - 2.0) * g1,
        1e-12,
    );
}

#[test]
fn anderson_darling_matches_handbook_1_3_5_14() {
    let f = [0.05_f64, 0.2, 0.35, 0.6, 0.7, 0.95];
    let n = f.len();
    let mut s = 0.0;
    for i in 1..=n {
        s += (2.0 * num(i) - 1.0) / num(n) * (f[i - 1].ln() + (1.0 - f[n - i]).ln());
    }
    let mut d = f;
    close(
        anderson_darling_one_sample(&mut d).unwrap().statistic,
        -num(n) - s,
        1e-12,
    );
}

#[test]
fn ks_one_sample_matches_handbook_1_3_5_16() {
    let f = [0.05_f64, 0.2, 0.35, 0.6, 0.7, 0.95];
    let n = num(f.len());
    let mut d = 0.0_f64;
    for (j, u) in f.iter().enumerate() {
        let i = num(j) + 1.0;
        d = d.max(u - (i - 1.0) / n).max(i / n - u);
    }
    let mut c = f;
    let mut scratch = vec![0.0_f64; ks_one_sample_work_len(6)];
    let r = ks_one_sample(&mut c, Method::Asymptotic, &mut scratch).unwrap();
    close(r.statistic, d, 1e-12);
}

#[test]
fn kruskal_wallis_matches_handbook_7_4_1() {
    let g: [&[f64]; 3] = [&[1.5, 4.5, 2.5], &[3.5, 6.5], &[5.5, 7.5, 8.5]];
    let all: Vec<f64> = g.iter().flat_map(|x| x.iter().copied()).collect();
    let rank = |v: f64| {
        all.iter()
            .filter(|w| **w < v)
            .count()
            .to_string()
            .parse::<f64>()
            .unwrap()
            + 1.0
    };
    let n = num(all.len());
    let sum: f64 = g
        .iter()
        .map(|x| x.iter().map(|v| rank(*v)).sum::<f64>().powi(2) / num(x.len()))
        .sum();
    let h = 12.0 / (n * (n + 1.0)) * sum - 3.0 * (n + 1.0);
    let mut scratch = [0.0_f64; 16];
    let mut order = [0_usize; 8];
    let r = kruskal_wallis(&g, &mut scratch, &mut order).unwrap();
    close(r.h, h, 1e-12);
    close(r.df, 2.0, 0.0);
}

/// The count of the subsets of ranks with a given sum, by the recursion of handbook 7.3.5.
fn count(m: usize, n: usize, u: i64) -> f64 {
    if u < 0 {
        return 0.0;
    }
    if m == 0 || n == 0 {
        return if u == 0 { 1.0 } else { 0.0 };
    }
    count(m - 1, n, u - i64::try_from(n).unwrap()) + count(m, n - 1, u)
}

#[test]
fn mann_whitney_exact_matches_handbook_7_3_5() {
    let x = [1.1_f64, 4.2, 2.3];
    let y = [3.4_f64, 5.5, 6.6, 7.7];
    // Ranks of x in the pool are 1, 2 and 4: T = 7, U = 7 - 3 * 4 / 2 = 1 for x.
    let (m, n) = (3_usize, 4_usize);
    let u = 1_i64;
    let total: f64 = (0..=i64::try_from(m * n).unwrap())
        .map(|k| count(m, n, k))
        .sum();
    let tail: f64 = (0..=u).map(|k| count(m, n, k)).sum();
    let mut scratch = [0.0_f64; 7];
    let r = mann_whitney(
        &x,
        &y,
        Alternative::TwoSided,
        Method::Exact,
        false,
        &mut scratch,
    )
    .unwrap();
    close(r.p_value, (2.0 * tail / total).min(1.0), 1e-12);
}

#[test]
fn ljung_box_matches_handbook_6_4_4_8_1() {
    let y = [3.0_f64, 1.0, 4.0, 1.5, 5.0, 9.0, 2.0, 6.0];
    let n = y.len();
    let m = mean(&y);
    let c0: f64 = y.iter().map(|v| (v - m).powi(2)).sum::<f64>() / num(n);
    let r = |k: usize| (0..n - k).map(|t| (y[t] - m) * (y[t + k] - m)).sum::<f64>() / num(n) / c0;
    let nn = num(n);
    let q: f64 = (1..=3).map(|k| r(k).powi(2) / (nn - num(k))).sum::<f64>() * nn * (nn + 2.0);
    close(ljung_box(&y, 3).unwrap(), q, 1e-12);
}

#[test]
fn kaplan_meier_matches_handbook_8_2_1_5() {
    let v = [1.0_f64, 2.0, 3.0, 4.0, 5.0];
    let det = [true, false, true, true, true];
    let (mut order, mut ov, mut oc, mut var_) =
        ([0_usize; 5], [0.0_f64; 5], [0.0_f64; 5], [0.0_f64; 5]);
    let r = kaplan_meier(
        &v,
        &det,
        Censoring::Right,
        &mut order,
        &mut ov,
        &mut oc,
        &mut var_,
    )
    .unwrap();
    // R(t_i) = R(t_(i-1)) (n_i - 1) / n_i with n_i = 5, 3, 2, 1 at the failures 1, 3, 4, 5.
    let mut surv = 1.0;
    for (j, n_i) in [5.0_f64, 3.0, 2.0, 1.0].iter().enumerate() {
        surv *= (n_i - 1.0) / n_i;
        close(oc[j], 1.0 - surv, 1e-12);
    }
    assert_eq!(r.steps, 4);
}

#[test]
fn linear_fit_satisfies_normal_equations() {
    let x = [1.0_f64, 2.0, 4.0, 5.0, 7.0];
    let y = [2.1_f64, 3.9, 8.3, 9.6, 14.2];
    let f = linear_fit(&x, &y).unwrap();
    let res: Vec<f64> = x
        .iter()
        .zip(&y)
        .map(|(a, b)| b - f.intercept - f.slope * a)
        .collect();
    close(res.iter().sum::<f64>(), 0.0, 1e-12);
    close(
        res.iter().zip(&x).map(|(r, a)| r * a).sum::<f64>(),
        0.0,
        1e-12,
    );
    let (xb, yb) = (mean(&x), mean(&y));
    let sxx: f64 = x.iter().map(|a| (a - xb).powi(2)).sum();
    let sxy: f64 = x.iter().zip(&y).map(|(a, b)| (a - xb) * (b - yb)).sum();
    close(f.slope, sxy / sxx, 1e-12);
    close(f.intercept, yb - sxy / sxx * xb, 1e-12);
}

#[test]
fn cohen_d_hedges_g_follow_definitions() {
    let x = [1.0_f64, 2.0, 4.0, 7.0];
    let y = [3.0_f64, 5.0, 8.0, 9.0, 12.0];
    let (n1, n2) = (4.0, 5.0);
    let sp = (((n1 - 1.0) * var(&x) + (n2 - 1.0) * var(&y)) / (n1 + n2 - 2.0)).sqrt();
    let d = (mean(&x) - mean(&y)) / sp;
    close(cohen_d(&x, &y).unwrap(), d, 1e-12);
    close(
        hedges_g(&x, &y).unwrap(),
        d * (1.0 - 3.0 / (4.0 * (n1 + n2) - 9.0)),
        1e-12,
    );
}
