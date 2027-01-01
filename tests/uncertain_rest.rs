//! Independent first-order checks and audit coverage for the remaining number forms.

use num_core::measured::Measured;
use ricemath_descriptive_stats::{ecdf_tests, location};

// Given independent observations, when trimming, then the retained mean has derivative 1/(n-2k).
#[test]
fn trimmed_mean_uses_retained_derivatives_and_plain_bits() {
    let data = [1.0_f64, 2.0, 4.0, 10.0].map(|x| Measured::new(x, 0.1).unwrap());
    let mut work = [0.0; 4];
    let r = location::trimmed_mean_u(&data, 0.25, &mut work).unwrap();
    let plain = location::trimmed_mean(&mut [1.0_f64, 2.0, 4.0, 10.0], 0.25).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!((r.std_dev - 0.1 / 2.0_f64.sqrt()).abs() < 1e-14);
}

// Given independent observations, when winsorizing, then each retained endpoint has multiplicity k+1.
#[test]
fn winsorized_mean_uses_endpoint_derivatives_and_plain_bits() {
    let data = [10.0_f64, 4.0, 1.0, 2.0].map(|x| Measured::new(x, 0.1).unwrap());
    let r = location::winsorized_mean_u(&data, 0.25, &mut [0.0; 4]).unwrap();
    let plain = location::winsorized_mean(&mut [10.0_f64, 4.0, 1.0, 2.0], 0.25).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!((r.std_dev - 0.1 / 2.0_f64.sqrt()).abs() < 1e-14);
}

// Given a smooth survival function, when propagating its argument, then the series derivative agrees.
#[test]
fn tail_form_matches_an_independent_analytic_series() {
    let x = 1.5;
    let sd = 0.01;
    let derivative: f64 = (1..20)
        .map(|j| {
            let sign = if j % 2 == 1 { 1.0 } else { -1.0 };
            let j = f64::from(j);
            -8.0 * x * sign * j * j * (-2.0 * j * j * x * x).exp()
        })
        .sum();
    let r = ecdf_tests::kolmogorov_sf_u(Measured::new(x, sd).unwrap()).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ecdf_tests::kolmogorov_sf(x).unwrap().to_bits()
    );
    assert!((r.std_dev / (derivative.abs() * sd) - 1.0).abs() < 1e-6);
}

// Given any of the 26 assigned functions, when auditing the index, then it has a form or a concrete reason.
#[test]
fn all_twenty_six_names_have_a_form_or_a_reason() {
    for (module, names) in [
        (
            "ecdf_tests",
            "kolmogorov_sf kuiper_sf anderson_darling_sf anderson_darling_sf_at kolmogorov_exact_sf",
        ),
        ("fisher", "fisher_odds_ratio_interval"),
        (
            "censored",
            "kaplan_meier_at kaplan_meier_quantile kaplan_meier_interval",
        ),
        ("histogram", "kde_gaussian kde_gaussian_cdf"),
        ("location", "trimmed_mean winsorized_mean"),
        (
            "quantile",
            "quantile quantile_sorted weighted_quantile weighted_quantile_sorted",
        ),
        ("regression", "linear_band poly_fit theil_sen"),
        (
            "t_tests",
            "t_test_one_sample t_test_paired t_test_two_sample",
        ),
        (
            "whole_task",
            "describe_sample compare_two_groups compare_paired",
        ),
    ] {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let list =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for name in names.split_whitespace() {
            let row = list
                .lines()
                .find(|line| line.split('\t').next() == Some(name))
                .unwrap();
            let cells: Vec<_> = row.split('\t').collect();
            assert!(
                cells[3] == "yes" || cells[8].contains("uncertain: "),
                "{name}"
            );
            assert!(!cells[8].contains("uncertain: to do"), "{name}");
        }
    }
}

// Given a smooth Kuiper tail, when propagating, then its analytic series derivative agrees.
#[test]
fn kuiper_form_matches_analytic_series() {
    let x = 1.5_f64;
    let derivative: f64 = (1..20)
        .map(|j| {
            let j2 = f64::from(j * j);
            2.0 * (12.0 * j2 * x - 16.0 * j2 * j2 * x.powi(3)) * (-2.0 * j2 * x * x).exp()
        })
        .sum();
    let r = ecdf_tests::kuiper_sf_u(Measured::new(x, 0.01).unwrap()).unwrap();
    assert_eq!(
        r.value.to_bits(),
        ecdf_tests::kuiper_sf(x).unwrap().to_bits()
    );
    assert!((r.std_dev / (derivative.abs() * 0.01) - 1.0).abs() < 1e-6);
}

// Given n=1 and 1/2<d<1, when propagating its exact tail 2(1-d), then the slope magnitude is two.
#[test]
fn exact_tail_has_slope_two_and_plain_bits() {
    let r = ecdf_tests::kolmogorov_exact_sf_u(1, Measured::new(0.75, 0.01).unwrap(), &mut [0.0; 3])
        .unwrap();
    let p = ecdf_tests::kolmogorov_exact_sf(1, 0.75_f64, &mut [0.0; 3]).unwrap();
    assert_eq!(r.value.to_bits(), p.to_bits());
    assert!((r.std_dev - 0.02).abs() < 1e-12);
    assert!(ecdf_tests::kolmogorov_exact_sf_u(1, Measured::exact(0.75), &mut []).is_err());
}

// Given fixed-seed antithetic draws with small spread, when propagating AD tails, then Monte Carlo spread agrees.
#[test]
fn anderson_darling_forms_match_seeded_monte_carlo() {
    let mut seed = 719_u32;
    let mut draws = Vec::new();
    for _ in 0..16 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let z = (f64::from(seed) / f64::from(u32::MAX) - 0.5) * 2e-5;
        draws.extend([z, -z]);
    }
    let sd = (draws.iter().map(|z| z * z).sum::<f64>() / 32.0).sqrt();
    let input = Measured::new(1.5, sd).unwrap();
    for at in [false, true] {
        let f = |x| {
            if at {
                ecdf_tests::anderson_darling_sf_at(x, 1, 0.4)
            } else {
                ecdf_tests::anderson_darling_sf(x, 1)
            }
        };
        let r = if at {
            ecdf_tests::anderson_darling_sf_at_u(input, 1, 0.4)
        } else {
            ecdf_tests::anderson_darling_sf_u(input, 1)
        }
        .unwrap();
        let ys: Vec<_> = draws.iter().map(|z| f(1.5 + z).unwrap()).collect();
        let mean = ys.iter().sum::<f64>() / 32.0;
        let mc = (ys.iter().map(|y| (y - mean).powi(2)).sum::<f64>() / 32.0).sqrt();
        assert_eq!(r.value.to_bits(), f(1.5).unwrap().to_bits());
        assert!((r.std_dev / mc - 1.0).abs() < 1e-6, "{} {mc}", r.std_dev);
    }
}

// Given exact inputs, invalid inputs and selection ties, when propagating, then zero errors stay zero and unresolved slopes fail.
#[test]
fn exact_inputs_errors_ties_and_single_retained_value() {
    let tied = [Measured::new(2.0_f64, 0.1).unwrap(); 4];
    assert!(location::trimmed_mean_u(&tied, 0.25, &mut [0.0; 4]).is_err());
    assert!(location::winsorized_mean_u(&tied, 0.25, &mut [0.0; 4]).is_err());
    assert!(location::trimmed_mean_u(&tied, 0.25, &mut [0.0; 3]).is_err());
    assert!(location::trimmed_mean_u(&tied, 0.5, &mut [0.0; 4]).is_err());
    let exact = [Measured::exact(2.0_f64); 4];
    assert_eq!(
        location::trimmed_mean_u(&exact, 0.25, &mut [0.0; 4])
            .unwrap()
            .std_dev,
        0.0
    );
    let single = [1.0_f64, 3.0, 8.0].map(|x| Measured::new(x, 0.2).unwrap());
    assert_eq!(
        location::winsorized_mean_u(&single, 0.4, &mut [0.0; 3])
            .unwrap()
            .std_dev,
        0.2
    );
    assert_eq!(
        ecdf_tests::kuiper_sf_u(Measured::exact(1.5_f64))
            .unwrap()
            .std_dev,
        0.0
    );
    assert!(ecdf_tests::kolmogorov_sf_u(Measured::exact(-1.0_f64)).is_err());
    let near = ecdf_tests::kolmogorov_sf_u(Measured::new(0.1_f64, 0.1).unwrap()).unwrap();
    assert!(near.warning.is_some());
    let f32s = [1.0_f32, 2.0, 4.0, 10.0].map(|x| Measured::new(x, 0.1).unwrap());
    let r = location::trimmed_mean_u(&f32s, 0.25, &mut [0.0; 4]).unwrap();
    assert_eq!(r.value.to_bits(), 3.0_f32.to_bits());
}

// Given unequal observation errors, when selecting a mean, then discarded errors vanish and winsorized endpoints count twice.
#[test]
fn heterogeneous_errors_preserve_observation_identity() {
    let data = [
        (9.0, 100.0),
        (3.0, 0.2),
        (1.0, 100.0),
        (7.0, 0.4),
        (5.0, 0.3),
        (2.0, 0.1),
    ]
    .map(|(x, s)| Measured::new(x, s).unwrap());
    let mut work = [123.0; 7];
    let trim = location::trimmed_mean_u(&data, 0.2, &mut work).unwrap();
    let win = location::winsorized_mean_u(&data, 0.2, &mut work).unwrap();
    assert!((trim.std_dev - 0.3_f64.sqrt() / 4.0).abs() < 1e-14);
    assert!((win.std_dev - 0.15).abs() < 1e-14);
    assert_eq!(work[6], 123.0);
    assert_eq!(data[0].value(), 9.0);
}
