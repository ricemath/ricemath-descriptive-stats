//! Replay and property checks for robust location estimators.
mod common;
use common::Out;
use ricemath_descriptive_stats::location::{hodges_lehmann, trimmed_mean, winsorized_mean};
use ricemath_descriptive_stats::{Error, Float};

#[test]
fn trimmed_f64() {
    assert_eq!(
        common::replay::<f64, _>("trimmed_mean", |x, _, a| {
            trimmed_mean(&mut x.to_vec(), a[0]).map(Out::Value)
        }),
        (68, 5)
    );
}

#[test]
fn trimmed_f32() {
    assert_eq!(
        common::replay::<f32, _>("trimmed_mean", |x, _, a| {
            trimmed_mean(&mut x.to_vec(), a[0]).map(Out::Value)
        }),
        (68, 12)
    );
}

#[test]
fn winsorized_f64() {
    assert_eq!(
        common::replay::<f64, _>("winsorized_mean", |x, _, a| {
            winsorized_mean(&mut x.to_vec(), a[0]).map(Out::Value)
        }),
        (68, 5)
    );
}

#[test]
fn winsorized_f32() {
    assert_eq!(
        common::replay::<f32, _>("winsorized_mean", |x, _, a| {
            winsorized_mean(&mut x.to_vec(), a[0]).map(Out::Value)
        }),
        (68, 12)
    );
}

#[test]
fn hodges_f64() {
    assert_eq!(
        common::replay::<f64, _>("hodges_lehmann", |x, _, _| {
            hodges_lehmann(x, &mut vec![f64::ZERO; x.len() * (x.len() + 1) / 2]).map(Out::Value)
        }),
        (16, 3)
    );
}

#[test]
fn hodges_f32() {
    assert_eq!(
        common::replay::<f32, _>("hodges_lehmann", |x, _, _| {
            hodges_lehmann(x, &mut vec![f32::ZERO; x.len() * (x.len() + 1) / 2]).map(Out::Value)
        }),
        (16, 5)
    );
}

fn estimates(data: &[f64], p: f64) -> [f64; 3] {
    [
        trimmed_mean(&mut data.to_vec(), p).unwrap(),
        winsorized_mean(&mut data.to_vec(), p).unwrap(),
        hodges_lehmann(data, &mut vec![0.0; data.len() * (data.len() + 1) / 2]).unwrap(),
    ]
}

#[test]
fn zero_proportion_is_plain_mean() {
    // Given an unsorted sample, when no values are cut, then both means are the plain mean.
    let data = [2.0, 9.0, 4.0, 1.0, 7.0];
    let expected = data.iter().sum::<f64>() / 5.0;
    for result in [
        trimmed_mean(&mut data.clone(), 0.0),
        winsorized_mean(&mut data.clone(), 0.0),
    ] {
        assert!((result.unwrap() - expected).abs() <= 1e-14 * expected);
    }
}

#[test]
fn shift_scale_and_permutation() {
    // Given a sample, when shifted, scaled or reversed, then each estimate transforms accordingly.
    let data = [2.0, 9.0, 4.0, 1.0, 7.0];
    let shifted = data.map(|x| x + 50.0);
    let scaled = data.map(|x| x * 3.0);
    let mut reversed = data;
    reversed.reverse();
    for (((base, shift), scale), permuted) in estimates(&data, 0.2)
        .into_iter()
        .zip(estimates(&shifted, 0.2))
        .zip(estimates(&scaled, 0.2))
        .zip(estimates(&reversed, 0.2))
    {
        assert!((shift - (base + 50.0)).abs() <= 1e-13 * (base + 50.0).abs());
        assert!((scale - base * 3.0).abs() <= 1e-13 * (base * 3.0).abs());
        assert!((permuted - base).abs() <= 1e-13 * base.abs());
    }
}

#[test]
fn symmetry_and_outlier() {
    // Given symmetric data, when estimated, then all locations equal the centre.
    for estimate in estimates(&[1.0, 2.0, 3.0, 4.0, 5.0], 0.2) {
        assert!((estimate - 3.0).abs() <= 1e-14);
    }
    // Given one upper outlier, when moved far away, then trimming removes its influence.
    let original = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
    let moved = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 1e6];
    let [trim, _, hl] = estimates(&original, 0.2);
    let [moved_trim, _, moved_hl] = estimates(&moved, 0.2);
    assert!((trim - moved_trim).abs() <= 1e-14);
    let mut walsh = Vec::new();
    for (i, x) in original.iter().enumerate() {
        for y in original.iter().skip(i) {
            walsh.push((x + y) / 2.0);
        }
    }
    walsh.sort_by(f64::total_cmp);
    let mut largest = walsh.iter().rev();
    let gap = largest.next().unwrap() - largest.next().unwrap();
    assert!((moved_hl - hl).abs() <= gap);
    assert!(moved_hl < 10.0);
}

#[test]
fn exact_binary_cut_count() {
    // Given binary 0.3 and ten observations, when cutting, then exactly two per end are cut.
    let data = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 20.0, 100.0];
    assert!((trimmed_mean(&mut data.clone(), 0.3).unwrap() - 4.5).abs() <= 1e-14);
    assert!((winsorized_mean(&mut data.clone(), 0.3).unwrap() - 4.5).abs() <= 1e-14);
}

#[test]
fn input_order_and_scratch_contract() {
    // Given invalid inputs, when called, then the first invalid argument is reported without sorting.
    let mut data = [3.0, 1.0, 2.0];
    for result in [
        trimmed_mean(&mut data, 0.5),
        winsorized_mean(&mut data, 0.5),
    ] {
        assert!(matches!(
            result,
            Err(Error::InvalidInput {
                name: "proportion",
                ..
            })
        ));
    }
    assert_eq!(data, [3.0, 1.0, 2.0]);
    assert!(matches!(
        hodges_lehmann(&data, &mut [0.0; 5]),
        Err(Error::InvalidInput {
            name: "scratch",
            ..
        })
    ));
    assert!(matches!(
        trimmed_mean(&mut [f64::NAN], 0.5),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        winsorized_mean(&mut [], 0.5_f64),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    assert!(matches!(
        hodges_lehmann(&[f64::NAN], &mut []),
        Err(Error::InvalidInput { name: "data", .. })
    ));
    // Given surplus scratch, when Walsh averages are sorted, then the unused tail is unchanged.
    let mut scratch = [99.0; 8];
    assert!((hodges_lehmann(&data, &mut scratch).unwrap() - 2.0).abs() <= 1e-14);
    assert_eq!(scratch.get(6..), Some([99.0, 99.0].as_slice()));
    assert_eq!(data, [3.0, 1.0, 2.0]);
}
