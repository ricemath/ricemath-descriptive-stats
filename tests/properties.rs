//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_descriptive_stats::ecdf_tests::kolmogorov_sf;
use ricemath_descriptive_stats::regression::linear_fit;
use ricemath_descriptive_stats::streaming::RunningMoments;
use ricemath_descriptive_stats::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1.0),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn the_mean_shifts_and_scales_with_the_data() {
    law(
        13,
        [
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-9.0, 9.0),
            (0.5, 4.0),
        ],
        |[a, b, c, shift, scale]| {
            let base = mean(&[a, b, c]).unwrap();
            let moved = mean(&[a * scale + shift, b * scale + shift, c * scale + shift]).unwrap();
            close("mean", moved, base * scale + shift, 1e-12);
        },
    );
}

#[test]
fn the_variance_has_a_scale_law_and_a_shift_law() {
    law(
        17,
        [
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-9.0, 9.0),
            (0.5, 4.0),
        ],
        |[a, b, c, shift, scale]| {
            let base = variance(&[a, b, c], Bias::Corrected).unwrap();
            let moved = variance(
                &[a * scale + shift, b * scale + shift, c * scale + shift],
                Bias::Corrected,
            )
            .unwrap();
            close("variance", moved, base * scale * scale, 1e-10);
        },
    );
}

#[test]
fn the_median_and_the_quantile_agree_and_keep_the_order() {
    law(
        19,
        [
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (-50.0, 50.0),
            (0.0, 1.0),
        ],
        |[a, b, c, d, p]| {
            let low = quantile(&mut [a, b, c, d], p * 0.5, QuantileType::Type7).unwrap();
            let high = quantile(&mut [a, b, c, d], 0.5 + p * 0.5, QuantileType::Type7).unwrap();
            assert!(low <= high, "order: {low} > {high}");
            let middle = median(&mut [a, b, c, d]).unwrap();
            close(
                "median",
                middle,
                quantile(&mut [a, b, c, d], 0.5, QuantileType::Type7).unwrap(),
                1e-12,
            );
        },
    );
}

#[test]
fn the_correlation_is_symmetric_and_has_its_bounds() {
    law(
        23,
        [
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
        ],
        |[a, b, c, d, e, f]| {
            let (x, y) = ([a, b, c], [d, e, f]);
            let (Ok(r), Ok(s)) = (pearson(&x, &y), pearson(&y, &x)) else {
                return;
            };
            assert!((r - s).abs() <= 1e-15, "symmetry: {r} {s}");
            assert!(r.abs() <= 1.0, "bound: {r}");
        },
    );
}

#[test]
fn a_fitted_line_recovers_an_exact_line() {
    law(
        29,
        [(-5.0, 5.0), (0.5, 4.0), (0.5, 3.0)],
        |[slope, intercept, step]| {
            let x = [0.0, step, 2.0 * step, 3.0 * step];
            let y = x.map(|v| intercept + slope * v);
            if let Ok(fit) = linear_fit(&x, &y) {
                close("slope", fit.slope, slope, 1e-9);
                close("intercept", fit.intercept, intercept, 1e-9);
            }
        },
    );
}

#[test]
fn the_streaming_mean_equals_the_batch_mean() {
    law(
        31,
        [(-50.0, 50.0), (-50.0, 50.0), (-50.0, 50.0), (-50.0, 50.0)],
        |[a, b, c, d]| {
            let mut m = RunningMoments::<f64>::new();
            m.push_slice(&[a, b, c, d]).unwrap();
            close(
                "mean",
                m.mean().unwrap(),
                mean(&[a, b, c, d]).unwrap(),
                1e-12,
            );
            close(
                "variance",
                m.variance().unwrap(),
                variance(&[a, b, c, d], Bias::Corrected).unwrap(),
                1e-10,
            );
        },
    );
}

#[test]
fn the_adjusted_p_values_keep_their_order_and_bounds() {
    law(
        37,
        [(0.0001, 0.5), (0.0001, 0.5), (0.0001, 0.5)],
        |[a, b, c]| {
            let mut out = [0.0; 3];
            p_adjust(&[a, b, c], AdjustMethod::Bonferroni, &mut out, &mut [0; 3]).unwrap();
            for (adjusted, raw) in out.iter().zip([a, b, c]) {
                assert!(
                    *adjusted >= raw && *adjusted <= 1.0,
                    "bonferroni: {adjusted} for {raw}"
                );
            }
        },
    );
}

#[test]
fn the_kolmogorov_survival_function_falls() {
    law(41, [(0.2, 2.0), (0.0, 1.0)], |[x, gap]| {
        let (near, far) = (kolmogorov_sf(x).unwrap(), kolmogorov_sf(x + gap).unwrap());
        assert!(
            far <= near + 1e-15 && (0.0..=1.0).contains(&near),
            "falls: {near} {far}"
        );
    });
}

#[test]
fn the_rank_tests_do_not_depend_on_the_order_of_the_groups() {
    law(
        43,
        [
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
            (-9.0, 9.0),
        ],
        |[a, b, c, d, e, f]| {
            let (x, y) = ([a, b, c], [d, e, f]);
            let run = |x: &[f64], y: &[f64]| {
                mann_whitney(
                    x,
                    y,
                    Alternative::TwoSided,
                    Method::Asymptotic,
                    true,
                    &mut [0.0; 12],
                )
            };
            if let (Ok(r), Ok(s)) = (run(&x, &y), run(&y, &x)) {
                close("p", r.p_value, s.p_value, 1e-12);
            }
        },
    );
}
