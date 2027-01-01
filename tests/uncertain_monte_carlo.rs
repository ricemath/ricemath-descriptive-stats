//! Fixed-seed Monte Carlo checks of uncertainty forms omitted by the earlier tail test.

use num_core::measured::Measured;
use ricemath_descriptive_stats::{ecdf_tests, location};

const DRAWS: u32 = 32_768;
// Sampling error dominates first-order truncation at the small input spreads below.
// This relative bound allows 2.5% error and still detects a missing endpoint multiplicity.
const RELATIVE_TOLERANCE: f64 = 0.025;

struct Simulation {
    seed: u32,
    count: u32,
    mean: f64,
    squared_deviations: f64,
}

impl Simulation {
    fn new() -> Self {
        Self {
            seed: 719,
            count: 0,
            mean: 0.0,
            squared_deviations: 0.0,
        }
    }

    // Uniform perturbations have population variance sd^2; no propagated derivative is used.
    fn perturbation(&mut self, sd: f64) -> f64 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let uniform = (f64::from(self.seed) + 0.5) / (f64::from(u32::MAX) + 1.0);
        (2.0 * uniform - 1.0) * 3.0_f64.sqrt() * sd
    }

    fn observe(&mut self, value: f64) {
        self.count += 1;
        let delta = value - self.mean;
        self.mean += delta / f64::from(self.count);
        self.squared_deviations += delta * (value - self.mean);
    }

    fn check(&self, name: &str, propagated: f64) {
        assert_eq!(self.count, DRAWS);
        let simulated = (self.squared_deviations / f64::from(self.count - 1)).sqrt();
        assert!(
            propagated > 0.0 && simulated > 0.0,
            "{name}: nonpositive spread"
        );
        let relative_error = (propagated / simulated - 1.0).abs();
        assert!(
            relative_error < RELATIVE_TOLERANCE,
            "{name}: propagated={propagated}, simulated={simulated}, relative error={relative_error}"
        );
    }
}

// Given independent unequal errors and separated observations, when selecting either mean,
// then Monte Carlo spread agrees, including no trimming and a single retained observation.
#[test]
fn location_forms_match_fixed_seed_monte_carlo() {
    let values = [9.0, 3.0, 1.0, 7.0, 5.0];
    let errors = [0.003, 0.002, 0.004, 0.001, 0.005];
    let measured =
        core::array::from_fn::<_, 5, _>(|i| Measured::new(values[i], errors[i]).unwrap());
    for proportion in [0.0, 0.2, 0.4] {
        for winsorized in [false, true] {
            let predicted = if winsorized {
                location::winsorized_mean_u(&measured, proportion, &mut [0.0; 5])
            } else {
                location::trimmed_mean_u(&measured, proportion, &mut [0.0; 5])
            }
            .unwrap();
            let mut simulation = Simulation::new();
            for _ in 0..DRAWS {
                let mut sample = core::array::from_fn::<_, 5, _>(|i| {
                    values[i] + simulation.perturbation(errors[i])
                });
                let value = if winsorized {
                    location::winsorized_mean(&mut sample, proportion)
                } else {
                    location::trimmed_mean(&mut sample, proportion)
                }
                .unwrap();
                simulation.observe(value);
            }
            simulation.check(
                &format!("location: winsorized={winsorized}, proportion={proportion}"),
                predicted.std_dev,
            );
        }
    }
}

// Given small errors away from tail boundaries, when evaluating both series regions,
// then Monte Carlo spread agrees with each propagated asymptotic tail uncertainty.
#[test]
fn kolmogorov_and_kuiper_forms_match_fixed_seed_monte_carlo() {
    for center in [0.8, 1.5] {
        for kuiper in [false, true] {
            let sd = 0.0001;
            let input = Measured::new(center, sd).unwrap();
            let predicted = if kuiper {
                ecdf_tests::kuiper_sf_u(input)
            } else {
                ecdf_tests::kolmogorov_sf_u(input)
            }
            .unwrap();
            let mut simulation = Simulation::new();
            for _ in 0..DRAWS {
                let sample = center + simulation.perturbation(sd);
                let value = if kuiper {
                    ecdf_tests::kuiper_sf(sample)
                } else {
                    ecdf_tests::kolmogorov_sf(sample)
                }
                .unwrap();
                simulation.observe(value);
            }
            simulation.check(
                &format!("tail: kuiper={kuiper}, center={center}"),
                predicted.std_dev,
            );
        }
    }
}

// Given an exact finite-sample tail in its linear and matrix regions, when simulating
// small measurement errors, then Monte Carlo spread agrees with the propagated spread.
#[test]
fn exact_kolmogorov_form_matches_fixed_seed_monte_carlo() {
    for (n, center) in [(1, 0.75), (8, 0.3)] {
        let sd = 0.0001;
        let mut work = [0.0; 256];
        let predicted =
            ecdf_tests::kolmogorov_exact_sf_u(n, Measured::new(center, sd).unwrap(), &mut work)
                .unwrap();
        let mut simulation = Simulation::new();
        for _ in 0..DRAWS {
            let sample = center + simulation.perturbation(sd);
            let value = ecdf_tests::kolmogorov_exact_sf(n, sample, &mut work).unwrap();
            simulation.observe(value);
        }
        simulation.check(&format!("exact Kolmogorov: n={n}"), predicted.std_dev);
    }
}
