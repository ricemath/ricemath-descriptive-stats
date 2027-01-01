//! Fixed-seed laws for robust location, scale, t tests, variance tests and Wilcoxon.
#![cfg(test)]

use ricemath_descriptive_stats::scale::{mad, mad_normal, qn, sn};
use ricemath_descriptive_stats::variance_tests::{
    Centre, bartlett, bartlett_from_summary, brown_forsythe, f_test_variances, levene,
};
use ricemath_descriptive_stats::{
    Alternative, Bias, Method, TTestResult, Variances, ZeroMethod, cohen_d, hedges_g, mean,
    t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample,
    t_test_two_sample_from_summary, variance, wilcoxon,
};

// law elsewhere: location | tests/mutants_2_fisher_moments.rs::location_means_are_correctly_rounded_f32

const CASES: usize = 2000;

/// Xorshift64, with a separate nonzero seed in every law.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }

    fn number(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * f64::from(self.next()) / 4_294_967_296.0
    }

    // Finite slices of varying odd/even lengths, including the minimum of two.
    fn sample(&mut self) -> Vec<f64> {
        let n = 2 + usize::try_from(self.next() % 15).unwrap();
        (0..n).map(|_| self.number(-8.0, 8.0)).collect()
    }
}

fn close(got: f64, want: f64, bound: f64, input: &impl core::fmt::Debug) {
    assert!(
        (got - want).abs() <= bound,
        "got {got:e}, want {want:e}, bound {bound:e}; input={input:?}"
    );
}

fn scales(data: &[f64]) -> [f64; 4] {
    let n = data.len();
    [
        mad(&mut data.to_vec(), &mut vec![0.0; n]).unwrap(),
        mad_normal(&mut data.to_vec(), &mut vec![0.0; n]).unwrap(),
        qn(data, &mut vec![0.0; n * (n - 1) / 2]).unwrap(),
        sn(data, &mut vec![0.0; 2 * n]).unwrap(),
    ]
}

// spec/scale.yaml route O uses the values.tsv header: 16 eps times max |x|
// times the consistency constant. Sum both evaluation bounds after scaling.
#[test]
fn scale_reflection_and_translation_preserve_spread() {
    let mut random = Random(101);
    let constants = [
        1.0,
        ricemath_descriptive_stats::MAD_NORMAL,
        ricemath_descriptive_stats::QN_NORMAL,
        ricemath_descriptive_stats::SN_NORMAL,
    ];
    for _ in 0..CASES {
        let x = random.sample();
        let shift = random.number(-8.0, 8.0);
        let moved: Vec<_> = x.iter().map(|v| -2.0 * v + shift).collect();
        let max_x = x.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        let max_moved = moved.iter().fold(0.0_f64, |a, v| a.max(v.abs()));
        for ((before, after), constant) in scales(&x).into_iter().zip(scales(&moved)).zip(constants) {
            close(after, 2.0 * before,
                16.0 * f64::EPSILON * constant * (2.0 * max_x + max_moved),
                &(&x, shift));
        }
    }
}

// docs/methods/scale.md#mad_normal defines the product; identical evaluation
// has zero tolerance. The other estimates of constant data are exactly zero.
#[test]
fn scale_normalization_and_constant_sample_identities() {
    let mut random = Random(103);
    for _ in 0..CASES {
        let x = random.sample();
        let [raw, normal, _, _] = scales(&x);
        close(normal, raw * ricemath_descriptive_stats::MAD_NORMAL, 0.0, &x);
        let constant = vec![random.number(-8.0, 8.0); x.len()];
        for result in scales(&constant) {
            close(result, 0.0, 0.0, &constant);
        }
    }
}

// spec/t_tests.yaml route O: 1e-12 relative for t/df, 1e-10 for tails,
// SE and interval ends. Two evaluations contribute twice the stated bound.
fn same_t(a: TTestResult<f64>, b: TTestResult<f64>, input: &impl core::fmt::Debug) {
    for (got, want) in [(a.statistic, b.statistic), (a.df, b.df)] {
        close(got, want, 2e-12 * want.abs().max(1e-3), input);
    }
    for (got, want) in [
        (a.p_two_sided, b.p_two_sided), (a.p_less, b.p_less),
        (a.p_greater, b.p_greater), (a.standard_error, b.standard_error),
    ] {
        close(got, want, 2e-10 * want.abs(), input);
    }
    let scale = b.estimate.abs() + (b.ci_high - b.ci_low) / 2.0;
    for (got, want) in [(a.estimate, b.estimate), (a.ci_low, b.ci_low), (a.ci_high, b.ci_high)] {
        close(got, want, 2e-10 * scale, input);
    }
}

fn summary(x: &[f64]) -> (f64, f64, usize) {
    (mean(x).unwrap(), variance(x, Bias::Corrected).unwrap().sqrt(), x.len())
}

// Tolerance: spec/t_tests.yaml route O, applied by same_t. Paired equals the
// one-sample test of differences (docs/methods/t_tests.md#t_test_paired).
#[test]
fn t_tests_one_sample_summary_and_paired_difference_agree() {
    let mut random = Random(107);
    for _ in 0..CASES {
        let x = random.sample();
        let y: Vec<_> = (0..x.len()).map(|_| random.number(-8.0, 8.0)).collect();
        let difference: Vec<_> = x.iter().zip(&y).map(|(a, b)| a - b).collect();
        let mu0 = random.number(-4.0, 4.0);
        let confidence = random.number(0.8, 0.99);
        let input = (&x, &y, mu0, confidence);
        let (m, sd, n) = summary(&x);
        same_t(t_test_one_sample(&x, mu0, confidence).unwrap(),
            t_test_one_sample_from_summary(m, sd, n, mu0, confidence).unwrap(), &input);
        same_t(t_test_paired(&x, &y, confidence).unwrap(),
            t_test_one_sample(&difference, 0.0, confidence).unwrap(), &input);
    }
}

// Tolerance: spec/t_tests.yaml route O via same_t; effect sizes use two
// 1e-12 bounds. Identities follow docs/methods/t_tests.md#cohen_d and #hedges_g.
#[test]
fn t_tests_two_sample_summary_and_effect_sizes_agree() {
    let mut random = Random(109);
    for _ in 0..CASES {
        let (x, y) = (random.sample(), random.sample());
        let confidence = random.number(0.8, 0.99);
        let input = (&x, &y, confidence);
        let ((m1, s1, n1), (m2, s2, n2)) = (summary(&x), summary(&y));
        for variances in [Variances::Pooled, Variances::Welch] {
            same_t(t_test_two_sample(&x, &y, variances, confidence).unwrap(),
                t_test_two_sample_from_summary(m1, s1, n1, m2, s2, n2, variances, confidence).unwrap(),
                &input);
        }
        let t = t_test_two_sample(&x, &y, Variances::Pooled, confidence).unwrap();
        let (n1, n2) = (f64::from(u32::try_from(n1).unwrap()), f64::from(u32::try_from(n2).unwrap()));
        let d = cohen_d(&x, &y).unwrap();
        close(d, t.statistic * (1.0 / n1 + 1.0 / n2).sqrt(), 2e-12 * d.abs(), &input);
        let g = d * (1.0 - 3.0 / (4.0 * (n1 + n2) - 9.0));
        close(hedges_g(&x, &y).unwrap(), g, 2e-12 * g.abs(), &input);
    }
}

// Tolerance: spec/t_tests.yaml route O via same_t. Group exchange reverses
// estimates, t and interval ends and swaps the one-sided tails.
#[test]
fn t_tests_group_exchange_reverses_the_difference() {
    let mut random = Random(113);
    for _ in 0..CASES {
        let (x, y) = (random.sample(), random.sample());
        let confidence = random.number(0.8, 0.99);
        for variances in [Variances::Pooled, Variances::Welch] {
            let mut expected = t_test_two_sample(&x, &y, variances, confidence).unwrap();
            expected.statistic = -expected.statistic;
            expected.estimate = -expected.estimate;
            (expected.p_less, expected.p_greater) = (expected.p_greater, expected.p_less);
            (expected.ci_low, expected.ci_high) = (-expected.ci_high, -expected.ci_low);
            same_t(t_test_two_sample(&y, &x, variances, confidence).unwrap(), expected,
                &(&x, &y, confidence, variances));
        }
    }
}

const MODULES: [&str; 5] = [
    "location",
    "scale",
    "t_tests",
    "variance_tests",
    "wilcoxon",
];

#[test]
fn each_listed_module_has_a_law_or_a_reason() {
    let text = include_str!("module_laws_2.rs");
    for module in MODULES {
        let has_test = text.contains(&format!("\nfn {module}_"));
        let has_reason = text.lines().any(|line| {
            line.starts_with(&format!("// no law: {module} | "))
                || line.starts_with(&format!("// law elsewhere: {module} | "))
        });
        assert!(has_test || has_reason, "{module}: no law and no reason");
    }
}
