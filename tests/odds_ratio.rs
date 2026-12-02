//! Conditional odds ratio replay and interval properties.
mod common;
use ricemath_stats::fisher::{fisher_conditional_odds_ratio, fisher_odds_ratio_interval};
use ricemath_stats::{Alternative, Error, Float};

fn properties<T: Float>() -> Result<(), Error> {
    for table in [
        [[8, 2], [1, 5]],
        [[1, 9], [11, 3]],
        [[250, 250], [250, 250]],
    ] {
        let estimate = fisher_conditional_odds_ratio::<T>(table)?;
        let [[a, b], [c, d]] = table;
        let swapped = [[c, d], [a, b]];
        let inverse = fisher_conditional_odds_ratio::<T>(swapped)?;
        let close = |x: T, y: T| assert!((x * y - T::ONE).abs() <= T::from_f64(128.0) * T::EPSILON);
        close(estimate, inverse);
        for alternative in [
            Alternative::TwoSided,
            Alternative::Less,
            Alternative::Greater,
        ] {
            let (lower, upper) = fisher_odds_ratio_interval(table, T::from_f64(0.95), alternative)?;
            assert!(lower <= estimate && estimate <= upper);
            let (l, u) = fisher_odds_ratio_interval(table, T::from_f64(0.99), alternative)?;
            assert!(l <= lower && u >= upper);
            if alternative == Alternative::TwoSided {
                let (l, u) = fisher_odds_ratio_interval(swapped, T::from_f64(0.95), alternative)?;
                close(lower, u);
                close(upper, l);
            }
        }
    }
    for confidence in [-1.0, 0.0, 1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            fisher_odds_ratio_interval(
                [[1, 2], [3, 4]],
                T::from_f64(confidence),
                Alternative::Less
            ),
            Err(Error::InvalidInput {
                name: "confidence",
                ..
            })
        ));
    }
    Ok(())
}

#[test]
fn conditional_properties() -> Result<(), Error> {
    properties::<f64>()?;
    properties::<f32>()
}

#[test]
fn existing_fisher_replay() {
    assert_eq!(
        common::replay::<f64, _>("fisher_exact", |_, _, a| {
            ricemath_stats::fisher::fisher_exact(
                [
                    [common::count(a[0]), common::count(a[1])],
                    [common::count(a[2]), common::count(a[3])],
                ],
                common::alternative(a[4]),
            )
            .map(common::Out::from)
        }),
        (76, 3)
    );
}

fn check<T: Float>(got: T, oracle: &str, scale: &str, external: &str) {
    let (o, s, x) = (
        oracle.parse::<f64>().unwrap(),
        scale.parse::<f64>().unwrap(),
        external.parse::<f64>().unwrap(),
    );
    let y = got.to_f64();
    if o.is_finite() {
        assert!(
            (y - o).abs() <= 64.0 * T::EPSILON.to_f64() * s,
            "{y} != {o}"
        );
        assert!((y - x).abs() <= 64.0 * T::EPSILON.to_f64() * s + (o - x).abs());
    } else {
        assert!(y.to_bits() == o.to_bits() || (y.is_nan() && o.is_nan()));
    }
}

fn replay<T: Float>(data: &str) {
    let mut counts = [0; 4];
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 14);
        let table = std::array::from_fn(|row| {
            std::array::from_fn(|col| fields[1 + 2 * row + col].parse().unwrap())
        });
        let alternative = match fields[6] {
            "less" => Alternative::Less,
            "greater" => Alternative::Greater,
            _ => Alternative::TwoSided,
        };
        let estimate_row = fields[0] == "fisher_conditional_odds_ratio";
        let result = if estimate_row {
            counts[0] += 1;
            fisher_conditional_odds_ratio::<T>(table).map(|v| (v, T::NAN))
        } else {
            assert_eq!(fields[0], "fisher_odds_ratio_interval");
            counts[1] += 1;
            fisher_odds_ratio_interval(table, T::from_f64(fields[5].parse().unwrap()), alternative)
        };
        if fields[7] == "ok" {
            let (l, u) = result.unwrap();
            check(l, fields[8], fields[9], fields[12]);
            if !estimate_row {
                check(u, fields[10], fields[11], fields[13]);
            }
        } else {
            counts[if estimate_row { 2 } else { 3 }] += 1;
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == fields[7]));
        }
    }
    assert_eq!(counts, [12, 15, 2, 5]);
}

#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/odds_ratio.tsv"));
}

#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/odds_ratio_f32.tsv"));
}
