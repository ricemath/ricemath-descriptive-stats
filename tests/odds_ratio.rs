//! Conditional odds ratio replay and interval properties.
use ricemath_stats::fisher::{fisher_conditional_odds_ratio, fisher_odds_ratio_interval};
use ricemath_stats::{Alternative, Error, Float};

#[test]
fn conditional_properties() -> Result<(), Error> {
    let table = [[8, 2], [1, 5]];
    let estimate = fisher_conditional_odds_ratio::<f64>(table)?;
    let (lower, upper) = fisher_odds_ratio_interval(table, 0.95, Alternative::TwoSided)?;
    assert!(lower <= estimate && estimate <= upper);
    let swapped = [[1, 5], [8, 2]];
    let inverse = fisher_conditional_odds_ratio::<f64>(swapped)?;
    assert!((estimate * inverse - 1.0).abs() < 1e-12);
    let (l, u) = fisher_odds_ratio_interval(swapped, 0.95, Alternative::TwoSided)?;
    assert!((lower * u - 1.0).abs() < 1e-12);
    assert!((upper * l - 1.0).abs() < 1e-12);
    let (l, u) = fisher_odds_ratio_interval(table, 0.99, Alternative::TwoSided)?;
    assert!(l <= lower && u >= upper);
    Ok(())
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
        let [
            function,
            a,
            b,
            c,
            d,
            confidence,
            alternative,
            error,
            o,
            scale,
            upper,
            upper_scale,
            x,
            x_upper,
        ] = fields.as_slice()
        else {
            panic!("bad fixture row")
        };
        let table = [
            [a.parse().unwrap(), b.parse().unwrap()],
            [c.parse().unwrap(), d.parse().unwrap()],
        ];
        let alternative = match *alternative {
            "less" => Alternative::Less,
            "greater" => Alternative::Greater,
            _ => Alternative::TwoSided,
        };
        let estimate_row = *function == "fisher_conditional_odds_ratio";
        let result = if estimate_row {
            counts[0] += 1;
            fisher_conditional_odds_ratio::<T>(table).map(|v| (v, T::NAN))
        } else {
            assert_eq!(*function, "fisher_odds_ratio_interval");
            counts[1] += 1;
            fisher_odds_ratio_interval(table, T::from_f64(confidence.parse().unwrap()), alternative)
        };
        if *error == "ok" {
            let (l, u) = result.unwrap();
            check(l, o, scale, x);
            if !estimate_row {
                check(u, upper, upper_scale, x_upper);
            }
        } else {
            counts[if estimate_row { 2 } else { 3 }] += 1;
            assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == *error));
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
