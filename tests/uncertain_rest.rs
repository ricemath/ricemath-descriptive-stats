//! Independent first-order checks and audit coverage for the remaining number forms.

use num_core::measured::Measured;
use ricemath_descriptive_stats::{ecdf_tests, location};

// Given independent observations, when trimming, then the retained mean has derivative 1/(n-2k).
#[test]
fn trimmed_mean_uses_retained_derivatives_and_plain_bits() {
    let data = [1.0, 2.0, 4.0, 10.0].map(|x| Measured::new(x, 0.1).unwrap());
    let mut work = [0.0; 4];
    let r = location::trimmed_mean_u(&data, 0.25, &mut work).unwrap();
    let plain = location::trimmed_mean(&mut [1.0, 2.0, 4.0, 10.0], 0.25).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!((r.std_dev - 0.1 / 2.0_f64.sqrt()).abs() < 1e-14);
}

// Given independent observations, when winsorizing, then each retained endpoint has multiplicity k+1.
#[test]
fn winsorized_mean_uses_endpoint_derivatives_and_plain_bits() {
    let data = [10.0, 4.0, 1.0, 2.0].map(|x| Measured::new(x, 0.1).unwrap());
    let r = location::winsorized_mean_u(&data, 0.25, &mut [0.0; 4]).unwrap();
    let plain = location::winsorized_mean(&mut [10.0, 4.0, 1.0, 2.0], 0.25).unwrap();
    assert_eq!(r.value.to_bits(), plain.to_bits());
    assert!((r.std_dev - 0.1 / 2.0_f64.sqrt()).abs() < 1e-14);
}

// Given a smooth survival function, when propagating its argument, then the series derivative agrees.
#[test]
fn tail_form_matches_an_independent_analytic_series() {
    let x = 1.5;
    let sd = 0.01;
    let derivative: f64 = (1..20).map(|j| {
        let j = f64::from(j);
        let sign = if j % 2.0 == 1.0 { 1.0 } else { -1.0 };
        -8.0 * x * sign * j * j * (-2.0 * j * j * x * x).exp()
    }).sum();
    let r = ecdf_tests::kolmogorov_sf_u(Measured::new(x, sd).unwrap()).unwrap();
    assert_eq!(r.value.to_bits(), ecdf_tests::kolmogorov_sf(x).unwrap().to_bits());
    assert!((r.std_dev / (derivative.abs() * sd) - 1.0).abs() < 1e-6);
}
