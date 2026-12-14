//! Batch functions: each lane has the bits or the error of the scalar function.
mod common;
use common::Row;
use ricemath_descriptive_stats::batch::{
    BatchError, batch_kernel, mean_batch, pearson_batch, weighted_mean_batch,
};
use ricemath_descriptive_stats::{Error, Float, mean, pearson, weighted_mean};

type Lane<T> = Result<T, Error>;

fn same<T: Float>(a: &Lane<T>, b: &Lane<T>) -> bool {
    match (a, b) {
        (Ok(p), Ok(q)) => p.to_f64().to_bits() == q.to_f64().to_bits(),
        _ => a == b,
    }
}

/// The samples of a fixture row, in the type `T`.
fn pair<T: Float>(
    r: &Row,
    samples: &std::collections::HashMap<String, Vec<f64>>,
) -> (Vec<T>, Vec<T>) {
    let get = |i: usize| -> Vec<T> {
        r.samples
            .get(i)
            .and_then(|n| samples.get(n))
            .map(|d| d.iter().map(|&v| T::from_f64(v)).collect())
            .unwrap_or_default()
    };
    (get(0), get(1))
}

/// Runs the three batch functions on `lanes` copies of a row and compares with the scalar ones.
fn check_rows<T: Float>(lanes: usize) {
    let samples = common::samples();
    for r in common::load::<T>() {
        let (x, y) = pair::<T>(&r, &samples);
        if x.is_empty() || (r.function != "mean" && y.len() != x.len()) {
            continue;
        }
        let rep = |v: &[T]| v.repeat(lanes);
        let mut out = vec![Ok(T::ZERO); lanes];
        let (want, got): (Lane<T>, Option<Result<(), BatchError>>) = match r.function.as_str() {
            "mean" => (mean(&x), Some(mean_batch(&rep(&x), x.len(), &mut out))),
            "weighted_mean" => (
                weighted_mean(&x, &y),
                Some(weighted_mean_batch(&rep(&x), &rep(&y), x.len(), &mut out)),
            ),
            "pearson" => (
                pearson(&x, &y),
                Some(pearson_batch(&rep(&x), &rep(&y), x.len(), &mut out)),
            ),
            _ => continue,
        };
        assert_eq!(got, Some(Ok(())));
        for lane in &out {
            assert!(
                same(lane, &want),
                "{} {}: {lane:?} vs {want:?}",
                r.function,
                r.variant
            );
        }
    }
}

#[test]
fn fixture_rows_match_scalar_f64() {
    for lanes in [0, 1, 63, 64, 65, 200] {
        check_rows::<f64>(lanes);
    }
}

#[test]
fn fixture_rows_match_scalar_f32() {
    for lanes in [0, 1, 63, 64, 65, 200] {
        check_rows::<f32>(lanes);
    }
}

#[test]
fn bad_value_in_one_lane_only() {
    for bad in [f64::NAN, f64::INFINITY] {
        let mut data = [1.0, 2.0, 4.0].repeat(65);
        data[3 * 64 + 1] = bad;
        let mut out = vec![Ok(0.0); 65];
        mean_batch(&data, 3, &mut out).unwrap();
        for (i, lane) in out.iter().enumerate() {
            let want = mean(data.get(i * 3..i * 3 + 3).unwrap());
            assert!(same(lane, &want));
            assert_eq!(lane.is_err(), i == 64, "lane {i}");
        }
    }
    let mut out = [Ok(0.0_f32); 2];
    let (x, y) = (
        [1.0, 2.0, 3.0, 5.0, 5.0, 5.0],
        [2.0, 4.0, 7.0, 1.0, 2.0, 3.0],
    );
    pearson_batch(&x, &y, 3, &mut out).unwrap();
    assert!(out[0].is_ok());
    assert!(matches!(out[1], Err(Error::NoValue { .. })));
}

#[test]
fn wrong_lengths_write_nothing() {
    let mark = Ok(7.0_f64);
    let mut out = [mark; 2];
    let x = [1.0, 2.0, 3.0, 4.0];
    assert_eq!(mean_batch(&x, 0, &mut out), Err(BatchError::ZeroRowLength));
    assert_eq!(
        mean_batch(&x, 3, &mut out),
        Err(BatchError::LengthMismatch { name: "data" })
    );
    assert_eq!(
        mean_batch(&x, usize::MAX, &mut out),
        Err(BatchError::LengthMismatch { name: "data" })
    );
    assert_eq!(
        weighted_mean_batch(&x, &x[..2], 2, &mut out),
        Err(BatchError::LengthMismatch { name: "weights" })
    );
    assert_eq!(
        weighted_mean_batch(&x[..2], &x, 2, &mut out),
        Err(BatchError::LengthMismatch { name: "data" })
    );
    assert_eq!(
        pearson_batch(&x, &x[..3], 2, &mut out),
        Err(BatchError::LengthMismatch { name: "y" })
    );
    assert_eq!(
        pearson_batch(&x[..3], &x, 2, &mut out),
        Err(BatchError::LengthMismatch { name: "x" })
    );
    assert_eq!(out, [mark; 2]);
    assert!(BatchError::ZeroRowLength.to_string().contains("row_len"));
}

#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}
