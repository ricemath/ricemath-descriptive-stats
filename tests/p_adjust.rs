//! Tests of the p-value adjustments: the rejection sets against the exact step rules, the hand
//! case, and one invalid input for each limited argument.

use ricemath_descriptive_stats::{AdjustMethod, Error, p_adjust, reject};

const CASES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/p_adjust_cases.tsv"
);

const TOL: f64 = 1e-12;

fn method_of(name: &str) -> AdjustMethod {
    match name {
        "bonferroni" => AdjustMethod::Bonferroni,
        "sidak" => AdjustMethod::Sidak,
        "holm" => AdjustMethod::Holm,
        "holm_sidak" => AdjustMethod::HolmSidak,
        "hochberg" => AdjustMethod::Hochberg,
        "bh" => AdjustMethod::BenjaminiHochberg,
        "by" => AdjustMethod::BenjaminiYekutieli,
        other => panic!("unknown method {other}"),
    }
}

fn parse_list(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .map(|t| t.parse::<f64>().expect("fixture p-value"))
        .collect()
}

#[test]
fn rejection_sets_match_exact_step_rules() {
    let text = std::fs::read_to_string(CASES).expect("fixture file");
    let mut lists: Vec<Vec<f64>> = Vec::new();
    let mut checked = 0_usize;
    for line in text.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match f.first().copied() {
            Some("P") => lists.push(parse_list(f[2])),
            Some("R") => {
                let p = &lists[f[1].parse::<usize>().expect("id")];
                let method = method_of(f[2]);
                let alpha: f64 = f[3].parse().expect("alpha");
                let want: Vec<bool> = f[4].bytes().map(|b| b == b'1').collect();
                let m = p.len();
                assert_eq!(want.len(), m, "flags length");

                // Adjusted values: the set {adjusted <= alpha} is the rule's set.
                let (mut adj, mut work) = (vec![0.0_f64; m], vec![0_usize; m]);
                p_adjust(p, method, &mut adj, &mut work).unwrap();
                let by_adjusted: Vec<bool> = adj.iter().map(|&a| a <= alpha).collect();
                assert_eq!(
                    by_adjusted, want,
                    "adjusted set, method {}, alpha {alpha}",
                    f[2]
                );

                // The step rule itself, applied to the p-values.
                let mut flags = vec![false; m];
                let count = reject(p, alpha, method, &mut flags, &mut work).unwrap();
                assert_eq!(flags, want, "rule set, method {}, alpha {alpha}", f[2]);
                assert_eq!(count, want.iter().filter(|&&b| b).count());
                checked += 1;
            }
            _ => {}
        }
    }
    assert!(
        checked > 6000,
        "most lists, methods and alphas are checked: {checked}"
    );
}

#[test]
fn hand_case_matches_exact_adjusted_values() {
    let text = std::fs::read_to_string(CASES).expect("fixture file");
    let p = [0.01_f64, 0.04, 0.03, 0.005];
    let (mut out, mut work) = ([0.0_f64; 4], [0_usize; 4]);
    for line in text.lines().filter(|l| l.starts_with("H\t")) {
        let f: Vec<&str> = line.split('\t').collect();
        let method = method_of(f[1]);
        p_adjust(&p, method, &mut out, &mut work).unwrap();
        let want = parse_list(f[2]);
        for (got, exp) in out.iter().zip(want.iter()) {
            assert!((got - exp).abs() <= TOL, "{}: {got} vs {exp}", f[1]);
        }
    }
}

#[test]
fn ties_get_equal_adjusted_values_and_f32_works() {
    let p = [0.2_f32, 0.01, 0.2, 0.01];
    let (mut out, mut work) = ([0.0_f32; 4], [0_usize; 4]);
    for method in [
        AdjustMethod::Holm,
        AdjustMethod::Hochberg,
        AdjustMethod::BenjaminiHochberg,
        AdjustMethod::BenjaminiYekutieli,
    ] {
        p_adjust(&p, method, &mut out, &mut work).unwrap();
        assert_eq!(out[0], out[2]);
        assert_eq!(out[1], out[3]);
    }
}

#[test]
fn one_invalid_input_per_limited_argument() {
    let (mut out, mut work) = ([0.0_f64; 2], [0_usize; 2]);
    let mut flags = [false; 2];
    let good = [0.1_f64, 0.2];
    let empty: [f64; 0] = [];
    let is_invalid = |e: Result<(), Error>| matches!(e, Err(Error::InvalidInput { name: "p", .. }));

    assert!(is_invalid(p_adjust(
        &empty,
        AdjustMethod::Holm,
        &mut out,
        &mut work
    )));
    assert!(is_invalid(p_adjust(
        &[f64::NAN, 0.2],
        AdjustMethod::Holm,
        &mut out,
        &mut work
    )));
    assert!(is_invalid(p_adjust(
        &[-0.1_f64, 0.2],
        AdjustMethod::Holm,
        &mut out,
        &mut work
    )));
    assert!(is_invalid(p_adjust(
        &[1.5_f64, 0.2],
        AdjustMethod::Holm,
        &mut out,
        &mut work
    )));
    assert!(matches!(
        p_adjust(&good, AdjustMethod::Holm, &mut out[..1], &mut work),
        Err(Error::InvalidInput { name: "out", .. })
    ));
    assert!(matches!(
        p_adjust(&good, AdjustMethod::Holm, &mut out, &mut work[..1]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    for alpha in [0.0_f64, 1.0, -0.1, f64::NAN] {
        assert!(matches!(
            reject(&good, alpha, AdjustMethod::Holm, &mut flags, &mut work),
            Err(Error::InvalidInput { name: "alpha", .. })
        ));
    }
    assert!(matches!(
        reject(&good, 0.05, AdjustMethod::Holm, &mut flags[..1], &mut work),
        Err(Error::InvalidInput {
            name: "out_flags",
            ..
        })
    ));
}
