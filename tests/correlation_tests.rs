//! Given inline oracle rows, when correlation tests run, then O/X bounds and P hold.
use ricemath_descriptive_stats::correlation::{pearson, pearson_test, spearman, spearman_test};
use ricemath_descriptive_stats::{Alternative, Error, Float, TestResult};

fn call<T: Float>(
    f: &str,
    x: &[T],
    y: &[T],
    a: Alternative,
    room: usize,
) -> Result<TestResult<T>, Error> {
    if f == "pearson_test" {
        pearson_test(x, y, a)
    } else {
        spearman_test(x, y, a, &mut vec![T::ZERO; room])
    }
}

fn replay<T: Float>(text: &str) -> Result<(), Box<dyn core::error::Error>> {
    let mut counts = [0; 4];
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let [f, alt, xs, ys, room, error, r, p, scale, k, external] = c.as_slice() else {
            return Err("row shape".into());
        };
        let parse = |s: &str| -> Result<Vec<T>, core::num::ParseFloatError> {
            s.split(',')
                .filter(|v| !v.is_empty())
                .map(|v| v.parse::<f64>().map(T::from_f64))
                .collect()
        };
        let (x, y) = (parse(xs)?, parse(ys)?);
        let a = match *alt {
            "less" => Alternative::Less,
            "greater" => Alternative::Greater,
            _ => Alternative::TwoSided,
        };
        let result = call(f, &x, &y, a, room.parse()?);
        let index = usize::from(*f == "spearman_test") * 2;
        if *error != "-" {
            *counts.get_mut(index + 1).ok_or("count")? += 1;
            match result {
                Err(Error::InvalidInput { name, .. }) => assert_eq!(*error, name, "{line}"),
                Err(Error::NoValue { .. }) => assert_eq!(*error, "NoValue", "{line}"),
                _ => return Err(format!("wrong error: {line}").into()),
            }
            continue;
        }
        *counts.get_mut(index).ok_or("count")? += 1;
        let result = result?;
        let expected = T::from_f64(p.parse::<f64>()?).to_f64();
        let scale = scale.parse::<f64>()?;
        let bound = k.parse::<f64>()? * T::EPSILON.to_f64() * scale;
        assert!(
            (result.p_value.to_f64() - expected).abs() <= bound,
            "{line}: {result:?}, bound {bound}"
        );
        assert!(
            (result.p_value.to_f64() - external.parse::<f64>()?).abs()
                <= 1e-6 * (1.0 + scale) + bound,
            "X: {line}"
        );
        assert!(
            (result.statistic.to_f64() - r.parse::<f64>()?).abs() <= 64.0 * T::EPSILON.to_f64()
        );
        let coefficient = if *f == "pearson_test" {
            pearson(&x, &y)?
        } else {
            spearman(&x, &y, &mut vec![T::ZERO; 3 * x.len()])?
        };
        assert_eq!(result.statistic, coefficient);
        assert!(result.p_value >= T::ZERO && result.p_value <= T::ONE);
    }
    assert_eq!(counts, [16, 11, 16, 12]);
    Ok(())
}

fn properties<T: Float>() -> Result<(), Error> {
    let x = [1.0, 4.0, 2.5, 8.0, 5.0, 3.0].map(T::from_f64);
    let y = [2.0, 3.5, 1.0, 9.0, 4.0, 4.0].map(T::from_f64);
    for f in ["pearson_test", "spearman_test"] {
        for ys in [
            y,
            x,
            x.map(|v| -v),
            [1.0, -1.0, 0.0, 0.0, -1.0, 1.0].map(T::from_f64),
        ] {
            let less = call(f, &x, &ys, Alternative::Less, 18)?.p_value;
            let greater = call(f, &x, &ys, Alternative::Greater, 18)?.p_value;
            let two = call(f, &x, &ys, Alternative::TwoSided, 18)?.p_value;
            let bound = T::from_f64(64.0) * T::EPSILON;
            assert!((less + greater - T::ONE).abs() <= bound);
            assert!((two - T::TWO * less.min(greater)).abs() <= bound);
            for a in [
                Alternative::Less,
                Alternative::Greater,
                Alternative::TwoSided,
            ] {
                let original = call(f, &x, &ys, a, 18)?;
                let swapped = call(f, &ys, &x, a, 18)?;
                assert!((original.p_value - swapped.p_value).abs() <= bound);
                assert!((original.statistic - swapped.statistic).abs() <= bound);
            }
            let negated = call(f, &x, &ys.map(|v| -v), Alternative::Less, 18)?;
            assert!((greater - negated.p_value).abs() <= bound);
        }
    }
    Ok(())
}

#[test]
fn oracle_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/correlation_tests.tsv"))
}
#[test]
fn oracle_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/correlation_tests_f32.tsv"))
}
#[test]
fn properties_f64() -> Result<(), Error> {
    properties::<f64>()
}
#[test]
fn properties_f32() -> Result<(), Error> {
    properties::<f32>()
}
