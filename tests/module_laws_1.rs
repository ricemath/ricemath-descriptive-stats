//! Fixed-seed laws for ANOVA, autocorrelation, categorical, censored, Fisher and histogram modules.
#![cfg(test)]

use ricemath_descriptive_stats::autocorr::*;
use ricemath_descriptive_stats::histogram::*;
use ricemath_descriptive_stats::*;

const MODULES: [&str; 6] = [
    "anova",
    "autocorr",
    "categorical",
    "censored",
    "fisher",
    "histogram",
];

const CASES: usize = 2000;

/// Xorshift64; each law starts with its own fixed, nonzero seed.
struct Random(u64);

impl Random {
    fn word(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn integer(&mut self, low: usize, high: usize) -> usize {
        low + usize::try_from(self.word()).unwrap() % (high - low)
    }

    fn number(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.word()) / 4_294_967_296.0
    }

    /// Lengths 2..=20, finite values in [-8, 8], with nonzero variance.
    fn sample(&mut self) -> Vec<f64> {
        let mut values = vec![-8.0, 8.0];
        let n = self.integer(2, 21);
        values.extend((2..n).map(|_| self.number(-8.0, 8.0)));
        values
    }
}

fn number(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn close(got: f64, want: f64, tolerance: f64, input: &impl core::fmt::Debug) {
    assert!(
        (got - want).abs() <= tolerance * (1.0 + want.abs()),
        "input={input:?}: got {got:e}, want {want:e}, tolerance={tolerance:e}"
    );
}

fn checked<T>(result: Result<T, Error>, input: &impl core::fmt::Debug) -> T {
    result.unwrap_or_else(|error| panic!("input={input:?}: {error}"))
}

// Tolerances: spec/anova.yaml route O gives 1e-11 for statistics and 1e-9 for p.
// Apply twice those bounds when comparing two independently rounded evaluations.
#[test]
fn anova_raw_and_summary_agree() {
    let mut random = Random(101);
    for _ in 0..CASES {
        let k = random.integer(2, 7);
        let data: Vec<_> = (0..k).map(|_| random.sample()).collect();
        let groups: Vec<_> = data.iter().map(Vec::as_slice).collect();
        let counts: Vec<_> = data.iter().map(Vec::len).collect();
        let means: Vec<_> = data.iter().map(|g| checked(mean(g), &data)).collect();
        let sd: Vec<_> = data
            .iter()
            .map(|g| checked(variance(g, Bias::Corrected), &data).sqrt())
            .collect();
        let raw = checked(anova_one_way(&groups), &data);
        let summary = checked(anova_one_way_from_summary(&counts, &means, &sd), &data);
        for (a, b) in [
            (raw.f, summary.f),
            (raw.ss_between, summary.ss_between),
            (raw.ss_within, summary.ss_within),
        ] {
            close(a, b, 2e-11, &data);
        }
        close(raw.p_value, summary.p_value, 2e-9, &data);
    }
}

// Tolerances: spec/anova.yaml route O, doubled for two evaluations.
#[test]
fn anova_kruskal_is_invariant_under_increasing_affine_maps() {
    let mut random = Random(103);
    for _ in 0..CASES {
        let k = random.integer(2, 7);
        // Integer data in [-8, 8] deliberately exercise ties as well as unequal lengths.
        let data: Vec<Vec<f64>> = (0..k)
            .map(|_| random.sample().into_iter().map(f64::floor).collect())
            .collect();
        let scale = number(random.integer(1, 9));
        let shift = random.number(-4.0, 4.0);
        let moved: Vec<Vec<_>> = data
            .iter()
            .map(|g| g.iter().rev().map(|x| scale * x + shift).collect())
            .rev()
            .collect();
        let run = |d: &[Vec<f64>]| {
            let groups: Vec<_> = d.iter().map(Vec::as_slice).collect();
            let n: usize = d.iter().map(Vec::len).sum();
            checked(
                kruskal_wallis(&groups, &mut vec![0.0; 2 * n], &mut vec![0; n]),
                &d,
            )
        };
        let (a, b) = (run(&data), run(&moved));
        let input = (&data, scale, shift);
        close(a.h, b.h, 2e-11, &input);
        close(a.tie_correction, b.tie_correction, 2e-11, &input);
        close(a.p_value, b.p_value, 2e-9, &input);
    }
}

// Tolerance: spec/autocorr.yaml route O gives 1e-12 for f64; two evaluations use 2e-12.
#[test]
fn autocorr_normalization_and_divisors_agree() {
    let mut random = Random(107);
    for _ in 0..CASES {
        let data = random.sample();
        let n = data.len();
        let lag = random.integer(0, n);
        let (mut cb, mut cu, mut rb, mut ru) = (
            vec![0.0; lag + 1],
            vec![0.0; lag + 1],
            vec![0.0; lag + 1],
            vec![0.0; lag + 1],
        );
        checked(autocovariance_biased(&data, lag, &mut cb), &(&data, lag));
        checked(autocovariance_unbiased(&data, lag, &mut cu), &(&data, lag));
        checked(autocorrelation_biased(&data, lag, &mut rb), &(&data, lag));
        checked(autocorrelation_unbiased(&data, lag, &mut ru), &(&data, lag));
        let input = (&data, lag);
        close(
            cb[0],
            checked(variance(&data, Bias::Biased), &(&data, lag)),
            2e-12,
            &input,
        );
        for j in 0..=lag {
            close(cu[j], cb[j] * number(n) / number(n - j), 2e-12, &input);
            close(rb[j], cb[j] / cb[0], 2e-12, &input);
            close(ru[j], cu[j] / cu[0], 2e-12, &input);
        }
    }
}

// Tolerance: spec/autocorr.yaml route O, doubled for two evaluations.
#[test]
fn autocorr_ljung_box_is_invariant_under_time_reversal() {
    let mut random = Random(109);
    for _ in 0..CASES {
        let data = random.sample();
        let reversed: Vec<_> = data.iter().copied().rev().collect();
        let lag = random.integer(1, data.len());
        close(
            checked(ljung_box(&data, lag), &(&data, lag)),
            checked(ljung_box(&reversed, lag), &(&data, lag)),
            2e-12,
            &(&data, lag),
        );
    }
}

// Tolerances: spec/categorical.yaml route O gives 1e-12 (statistic), 1e-10 (p).
// Each comparison allows the sum of the two documented error bounds.
#[test]
fn categorical_transposition_preserves_independence_tests() {
    let mut random = Random(113);
    for _ in 0..CASES {
        let (rows, cols) = (random.integer(2, 6), random.integer(2, 6));
        // Positive whole counts keep every margin nonzero, including rectangular tables.
        let table: Vec<_> = (0..rows * cols)
            .map(|_| u64::from(random.word() % 100 + 1))
            .collect();
        let transposed: Vec<_> = (0..cols)
            .flat_map(|j| (0..rows).map(move |i| (i, j)))
            .map(|(i, j)| table[i * cols + j])
            .collect();
        let input = (&table, rows, cols);
        let a = checked(
            chi_square_independence::<f64>(&table, rows, cols, false),
            &input,
        );
        let b = checked(
            chi_square_independence::<f64>(&transposed, cols, rows, false),
            &input,
        );
        let g = checked(g_test_independence::<f64>(&table, rows, cols), &input);
        let h = checked(g_test_independence::<f64>(&transposed, cols, rows), &input);
        close(a.statistic, b.statistic, 2e-12, &input);
        close(a.p_value, b.p_value, 2e-10, &input);
        close(g.statistic, h.statistic, 2e-12, &input);
        close(g.p_value, h.p_value, 2e-10, &input);
        close(
            checked(cramers_v::<f64>(&table, rows, cols), &input),
            checked(cramers_v::<f64>(&transposed, cols, rows), &input),
            2e-12,
            &input,
        );
    }
}

// Tolerances: spec/categorical.yaml route O, doubled for paired evaluations.
#[test]
fn categorical_uniform_gof_and_binary_association_identities() {
    let mut random = Random(139);
    for _ in 0..CASES {
        let k = random.integer(2, 10);
        let observed: Vec<_> = (0..k).map(|_| u64::from(random.word() % 100 + 1)).collect();
        let total = number(usize::try_from(observed.iter().sum::<u64>()).unwrap());
        let expected = vec![total / number(k); k];
        let a = checked(chi_square_gof_uniform::<f64>(&observed), &observed);
        let b = checked(chi_square_gof(&observed, &expected, 0), &observed);
        close(a.statistic, b.statistic, 2e-12, &observed);
        close(a.p_value, b.p_value, 2e-10, &observed);
        let perfect = checked(
            g_test_gof(
                &observed,
                &observed
                    .iter()
                    .map(|&v| number(usize::try_from(v).unwrap()))
                    .collect::<Vec<_>>(),
                0,
            ),
            &observed,
        );
        close(perfect.statistic, 0.0, 1e-12, &observed);
        let [a, b, c, d] = core::array::from_fn(|_| u64::from(random.word() % 100 + 1));
        let table = [a, b, c, d];
        let phi = checked(phi_coefficient::<f64>(a, b, c, d), &table);
        close(
            checked(cramers_v::<f64>(&table, 2, 2), &table),
            phi.abs(),
            2e-12,
            &table,
        );
        for exact in [false, true] {
            let x = checked(mcnemar::<f64>(b, c, exact), &table);
            let y = checked(mcnemar::<f64>(c, b, exact), &table);
            close(x.statistic, y.statistic, 2e-12, &table);
            close(x.p_value, y.p_value, 2e-10, &table);
        }
        let mut e = [0.0; 4];
        checked(expected_counts(&table, 2, 2, &mut e), &table);
        close(
            e[0] + e[1],
            number(usize::try_from(a + b).unwrap()),
            1e-12,
            &table,
        );
        close(
            e[0] + e[2],
            number(usize::try_from(a + c).unwrap()),
            1e-12,
            &table,
        );
    }
}

// Tolerance: spec/censored.yaml route O gives 1e-13 (1 + |value|);
// comparing the two mean evaluations uses twice that bound.
#[test]
fn censored_without_limits_is_the_empirical_distribution() {
    let mut random = Random(127);
    for _ in 0..CASES {
        let data: Vec<_> = random.sample().into_iter().map(f64::floor).collect();
        let n = data.len();
        let detected = vec![true; n];
        let (mut order, mut values, mut cdf, mut var) =
            (vec![0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        for censoring in [Censoring::Left, Censoring::Right] {
            let km = checked(
                kaplan_meier(
                    &data,
                    &detected,
                    censoring,
                    &mut order,
                    &mut values,
                    &mut cdf,
                    &mut var,
                ),
                &(&data, censoring),
            );
            let steps = km.steps;
            for j in 0..steps {
                let expected = number(data.iter().filter(|&&x| x <= values[j]).count()) / number(n);
                close(cdf[j], expected, 1e-13, &data);
                close(
                    var[j],
                    expected * (1.0 - expected) / number(n),
                    1e-13,
                    &data,
                );
            }
            let p = random.number(0.01, 0.99);
            let q = checked(
                kaplan_meier_quantile(p, &values[..steps], &cdf[..steps], km.below_first),
                &(&data, censoring),
            );
            let at = checked(
                kaplan_meier_at(q, &values[..steps], &cdf[..steps], km.below_first),
                &(&data, censoring),
            );
            assert!(at >= p, "input={data:?}, p={p}, q={q}, F(q)={at}");
            let before = number(data.iter().filter(|&&x| x < q).count()) / number(n);
            assert!(before < p, "input={data:?}, p={p}, q={q}, F(q-)={before}");
            let m = checked(
                kaplan_meier_mean(&data, &detected, censoring, &mut order),
                &(&data, censoring),
            );
            close(
                m.mean,
                checked(mean(&data), &(&data, censoring)),
                2e-13,
                &data,
            );
            assert!(!m.restricted, "input={data:?}");
        }
    }
}

// Tolerance: spec/censored.yaml route O, doubled for paired evaluations.
// Reflection and shift laws are defined in docs/methods/censored.md.
#[test]
fn censored_mean_reflects_and_intervals_contain_the_estimate() {
    let mut random = Random(149);
    for _ in 0..CASES {
        let data = random.sample();
        let detected: Vec<_> = data
            .iter()
            .enumerate()
            .map(|(i, _)| i < 2 || random.word() % 2 == 0)
            .collect();
        let reflected: Vec<_> = data.iter().map(|v| -v).collect();
        let n = data.len();
        let right = checked(
            kaplan_meier_mean(&data, &detected, Censoring::Right, &mut vec![0; n]),
            &(&data, &detected),
        );
        let left = checked(
            kaplan_meier_mean(&reflected, &detected, Censoring::Left, &mut vec![0; n]),
            &(&data, &detected),
        );
        let input = (&data, &detected);
        close(right.mean, -left.mean, 2e-13, &input);
        close(right.variance, left.variance, 2e-13, &input);
        assert_eq!(right.restricted, left.restricted, "input={input:?}");
        let cdf = random.number(0.05, 0.95);
        let variance = random.number(0.001, 0.05);
        let level = random.number(0.5, 0.99);
        let a = checked(
            kaplan_meier_interval(cdf, variance, Censoring::Right, level),
            &(cdf, variance, level),
        );
        let b = checked(
            kaplan_meier_interval(1.0 - cdf, variance, Censoring::Left, level),
            &(cdf, variance, level),
        );
        let input = (cdf, variance, level);
        close(a.low, 1.0 - b.high, 2e-13, &input);
        close(a.high, 1.0 - b.low, 2e-13, &input);
        assert!(
            a.low <= cdf && cdf <= a.high,
            "input={input:?}, interval={a:?}"
        );
    }
}

// Tolerance: the exact support-endpoint cases in spec/odds_ratio.yaml need no rounding.
// Positive integer b,c,d in 1..=30 and zero a put the observation at the lower support endpoint.
#[test]
fn fisher_support_endpoint_has_zero_lower_bound() {
    let mut random = Random(131);
    for _ in 0..CASES {
        let [b, c, d] = core::array::from_fn(|_| u64::from(random.word() % 30 + 1));
        let table = [[0, b], [c, d]];
        let confidence = random.number(0.1, 0.99);
        let (lower, upper) = checked(
            fisher_odds_ratio_interval(table, confidence, Alternative::TwoSided),
            &(table, confidence),
        );
        assert_eq!(lower, 0.0, "input={table:?}, confidence={confidence}");
        assert!(
            upper.is_finite() && upper > 0.0,
            "input={table:?}, confidence={confidence}, upper={upper}"
        );
        let (open_lower, open_upper) = checked(
            fisher_odds_ratio_interval(table, confidence, Alternative::Greater),
            &(table, confidence),
        );
        assert_eq!(
            (open_lower, open_upper),
            (0.0, f64::INFINITY),
            "input={table:?}, confidence={confidence}"
        );
    }
}

// Tolerance: spec/odds_ratio.yaml route O uses k=64 conditioned bounds.
// tests/odds_ratio.rs::properties uses 128 eps for reciprocal products;
// apply that same bound here to the randomized row-swap identity.
#[test]
fn fisher_row_swap_reciprocates_interval_bounds() {
    let mut random = Random(151);
    for _ in 0..CASES {
        let [a, b, c, d] = core::array::from_fn(|_| u64::from(random.word() % 12 + 1));
        let table = [[a, b], [c, d]];
        let confidence = random.number(0.5, 0.99);
        let (lo, hi) = checked(
            fisher_odds_ratio_interval(table, confidence, Alternative::TwoSided),
            &(table, confidence),
        );
        let (swapped_lo, swapped_hi) = checked(
            fisher_odds_ratio_interval([[c, d], [a, b]], confidence, Alternative::TwoSided),
            &(table, confidence),
        );
        let input = (table, confidence);
        for product in [lo * swapped_hi, hi * swapped_lo] {
            assert!(
                (product - 1.0).abs() <= 128.0 * f64::EPSILON,
                "input={input:?}, product={product}"
            );
        }
    }
}

// Tolerance: spec/histogram.yaml route O gives 1e-12 for f64; counts are exact integers.
#[test]
fn histogram_counts_conserve_samples_and_density_integrates_to_one() {
    let mut random = Random(137);
    for _ in 0..CASES {
        let data = random.sample();
        let bins = random.integer(1, 10);
        let lo = -8.0;
        let hi = 8.0;
        let edges: Vec<_> = (0..=bins)
            .map(|i| lo + (hi - lo) * number(i) / number(bins))
            .collect();
        let (mut counts, mut equal, mut density) = (vec![0; bins], vec![0; bins], vec![0.0; bins]);
        let input = (&data, bins);
        let inside = checked(histogram_counts(&data, &edges, &mut counts), &(&data, bins));
        assert_eq!(inside, data.len(), "input={input:?}");
        assert_eq!(counts.iter().sum::<usize>(), inside, "input={input:?}");
        checked(
            histogram_equal_counts(&data, lo, hi, bins, &mut equal),
            &(&data, bins),
        );
        assert_eq!(counts, equal, "input={input:?}");
        checked(
            histogram_density(&data, &edges, &mut counts, &mut density),
            &(&data, bins),
        );
        let integral: f64 = density
            .iter()
            .zip(edges.windows(2))
            .map(|(d, e)| d * (e[1] - e[0]))
            .sum();
        close(integral, 1.0, 1e-12, &input);
    }
}

// Tolerance: spec/histogram.yaml route O gives 1e-12, doubled for paired evaluations.
// Scale laws follow the width and Gaussian kernel definitions in docs/methods/histogram.md.
#[test]
fn histogram_widths_and_kernels_follow_change_of_units() {
    let mut random = Random(157);
    for _ in 0..CASES {
        let data = random.sample();
        let scale = random.number(0.5, 4.0);
        let moved: Vec<_> = data.iter().map(|v| scale * v).collect();
        let input = (&data, scale);
        for width in [
            bin_width_sturges::<f64>,
            bin_width_scott,
            bandwidth_scott,
            bandwidth_silverman,
        ] {
            close(
                checked(width(&moved), &(&data, scale)),
                scale * checked(width(&data), &(&data, scale)),
                2e-12,
                &input,
            );
        }
        close(
            checked(
                bin_width_freedman_diaconis(&mut moved.clone()),
                &(&data, scale),
            ),
            scale
                * checked(
                    bin_width_freedman_diaconis(&mut data.clone()),
                    &(&data, scale),
                ),
            2e-12,
            &input,
        );
        let bandwidth = random.number(0.25, 4.0);
        let at = random.number(-10.0, 10.0);
        let input = (&data, scale, bandwidth, at);
        close(
            checked(
                kde_gaussian(&moved, scale * bandwidth, scale * at),
                &(&data, scale),
            ) * scale,
            checked(kde_gaussian(&data, bandwidth, at), &(&data, scale)),
            2e-12,
            &input,
        );
        close(
            checked(
                kde_gaussian_cdf(&moved, scale * bandwidth, scale * at),
                &(&data, scale),
            ),
            checked(kde_gaussian_cdf(&data, bandwidth, at), &(&data, scale)),
            2e-12,
            &input,
        );
    }
}

// Tolerance: spec/histogram.yaml route O gives 1e-12; paired densities use 2e-12.
// Unit weights reduce the weighted definitions in docs/methods/histogram.md to counts.
#[test]
fn histogram_unit_weights_agree_with_counts_and_equal_density() {
    let mut random = Random(163);
    for _ in 0..CASES {
        let data = random.sample();
        let bins = random.integer(1, 10);
        let edges: Vec<_> = (0..=bins)
            .map(|i| -8.0 + 16.0 * number(i) / number(bins))
            .collect();
        let weights = vec![1.0; data.len()];
        let (mut counts, mut sums, mut density, mut weighted, mut equal) = (
            vec![0; bins],
            vec![0.0; bins],
            vec![0.0; bins],
            vec![0.0; bins],
            vec![0.0; bins],
        );
        let total = checked(
            histogram_weighted(&data, &weights, &edges, &mut sums),
            &(&data, bins),
        );
        let input = (&data, bins);
        close(total, number(data.len()), 0.0, &input);
        checked(
            histogram_density(&data, &edges, &mut counts, &mut density),
            &(&data, bins),
        );
        checked(
            histogram_weighted_density(&data, &weights, &edges, &mut weighted),
            &(&data, bins),
        );
        checked(
            histogram_equal_density(&data, -8.0, 8.0, bins, &mut counts, &mut equal),
            &(&data, bins),
        );
        for i in 0..bins {
            close(sums[i], number(counts[i]), 0.0, &input);
            close(weighted[i], density[i], 2e-12, &input);
            close(equal[i], density[i], 2e-12, &input);
        }
    }
}

// Tolerance: spec/censored.yaml route O gives 1e-13 (1 + |value|), doubled for two calls.
// Symmetries follow the score and variance definitions in docs/methods/censored.md.
#[test]
fn censored_group_swap_reverses_logrank_and_preserves_kendall() {
    let mut random = Random(167);
    for _ in 0..CASES {
        let mut x = random.sample();
        x.push(random.number(-8.0, 8.0)); // At least three pairs for generalized Kendall.
        let mut y = vec![-8.0, 8.0];
        y.extend((2..x.len()).map(|_| random.number(-8.0, 8.0)));
        let xd: Vec<_> = (0..x.len())
            .map(|i| i < 2 || random.word() % 2 == 0)
            .collect();
        let yd: Vec<_> = (0..y.len())
            .map(|i| i < 2 || random.word() % 2 == 0)
            .collect();
        let input = (&x, &xd, &y, &yd);
        for censoring in [Censoring::Left, Censoring::Right] {
            for weight in [CensoredWeight::Logrank, CensoredWeight::Gehan] {
                let mut order = vec![0; x.len() + y.len()];
                let a = checked(
                    logrank_test(
                        &x,
                        &xd,
                        &y,
                        &yd,
                        censoring,
                        weight,
                        Alternative::TwoSided,
                        &mut order,
                    ),
                    &input,
                );
                let b = checked(
                    logrank_test(
                        &y,
                        &yd,
                        &x,
                        &xd,
                        censoring,
                        weight,
                        Alternative::TwoSided,
                        &mut order,
                    ),
                    &input,
                );
                close(a.score, -b.score, 2e-13, &input);
                close(a.variance, b.variance, 2e-13, &input);
                close(a.statistic, -b.statistic, 2e-13, &input);
                close(a.p_value, b.p_value, 2e-13, &input);
            }
            let a = checked(
                generalized_kendall(
                    &x,
                    &xd,
                    censoring,
                    &y,
                    &yd,
                    censoring,
                    Alternative::TwoSided,
                ),
                &input,
            );
            let b = checked(
                generalized_kendall(
                    &y,
                    &yd,
                    censoring,
                    &x,
                    &xd,
                    censoring,
                    Alternative::TwoSided,
                ),
                &input,
            );
            close(a.tau, b.tau, 2e-13, &input);
            close(a.variance, b.variance, 2e-13, &input);
            close(a.p_value, b.p_value, 2e-13, &input);
        }
    }
}

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_1.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
