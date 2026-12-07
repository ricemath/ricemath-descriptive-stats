//! Replay and distribution properties for Fisher's exact test.
mod common;
use common::Out;
use ricemath_descriptive_stats::fisher::fisher_exact;
use ricemath_descriptive_stats::{Alternative, Error};

#[test]
fn replay_f64() {
    assert_eq!(
        common::replay::<f64, _>("fisher_exact", |_, _, a| {
            fisher_exact::<f64>(
                [
                    [common::count(a[0]), common::count(a[1])],
                    [common::count(a[2]), common::count(a[3])],
                ],
                common::alternative(a[4]),
            )
            .map(Out::from)
        }),
        (76, 3)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        common::replay::<f32, _>("fisher_exact", |_, _, a| {
            fisher_exact::<f32>(
                [
                    [common::count(a[0]), common::count(a[1])],
                    [common::count(a[2]), common::count(a[3])],
                ],
                common::alternative(a[4]),
            )
            .map(Out::from)
        }),
        (73, 6)
    );
}

fn close(x: f64, y: f64) {
    assert!((x - y).abs() <= 1e-13 * x.abs().max(y.abs()), "{x} != {y}");
}

#[test]
fn transpose_and_row_swap() -> Result<(), Error> {
    for alternative in [
        Alternative::Less,
        Alternative::Greater,
        Alternative::TwoSided,
    ] {
        let original = fisher_exact::<f64>([[8, 2], [1, 5]], alternative)?;
        let transposed = fisher_exact::<f64>([[8, 1], [2, 5]], alternative)?;
        close(original.statistic, transposed.statistic);
        close(original.p_value, transposed.p_value);
        let opposite = match alternative {
            Alternative::Less => Alternative::Greater,
            Alternative::Greater => Alternative::Less,
            Alternative::TwoSided => Alternative::TwoSided,
        };
        let swapped = fisher_exact::<f64>([[1, 5], [8, 2]], opposite)?;
        close(original.statistic, 1.0 / swapped.statistic);
        close(original.p_value, swapped.p_value);
    }
    Ok(())
}

#[test]
fn inclusive_tails_and_two_sided_bound() -> Result<(), Error> {
    let less = fisher_exact::<f64>([[8, 2], [1, 5]], Alternative::Less)?.p_value;
    let greater = fisher_exact::<f64>([[8, 2], [1, 5]], Alternative::Greater)?.p_value;
    let previous = fisher_exact::<f64>([[7, 3], [2, 4]], Alternative::Less)?.p_value;
    let mass = less - previous;
    close(less + greater - mass, 1.0);
    let two = fisher_exact::<f64>([[8, 2], [1, 5]], Alternative::TwoSided)?.p_value;
    assert!(two >= less.min(greater));
    Ok(())
}

#[test]
fn zero_cells_and_equal_probabilities() -> Result<(), Error> {
    let separated = fisher_exact::<f64>([[3, 0], [0, 3]], Alternative::TwoSided)?;
    assert!(separated.statistic.is_infinite());
    for alternative in [
        Alternative::Less,
        Alternative::Greater,
        Alternative::TwoSided,
    ] {
        let empty = fisher_exact::<f64>([[0, 0], [0, 0]], alternative)?;
        assert!(empty.statistic.is_nan());
        close(empty.p_value, 1.0);
        let equal = fisher_exact::<f64>([[3, 3], [3, 3]], Alternative::TwoSided)?;
        close(equal.p_value, 1.0);
    }
    Ok(())
}

#[test]
fn count_limits_and_overflow() {
    for table in [
        [[1 << 52, 1 << 52], [0, 1]],
        [[1 << 52, 1 << 52], [0, 0]],
        [[u64::MAX, 1], [0, 0]],
    ] {
        assert!(matches!(
            fisher_exact::<f64>(table, Alternative::Less),
            Err(Error::InvalidInput { name: "table", .. })
        ));
    }
    assert!(matches!(
        fisher_exact::<f32>([[1 << 23, 1 << 23], [0, 0]], Alternative::Less),
        Err(Error::InvalidInput { name: "table", .. })
    ));
}
