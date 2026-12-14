//! Batch functions: each lane has the bits or the error of the scalar function.
mod common;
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

/// Checks fixture bounds and scalar equivalence for every representable batch row.
fn check_rows<T: Float>(lanes: usize) {
    for name in ["mean", "weighted_mean", "pearson"] {
        common::replay::<T, _>(name, |x, y, _| {
            let want = match name {
                "mean" => mean(x),
                "weighted_mean" => weighted_mean(x, y),
                _ => pearson(x, y),
            };
            // Empty or unequal samples are scalar input errors; batch shape errors are
            // checked separately because a batch has one common, positive row length.
            if x.is_empty() || (name != "mean" && y.len() != x.len()) {
                return want.map(common::Out::Value);
            }
            let mut out = vec![Ok(T::ZERO); lanes];
            let data = x.repeat(lanes);
            let other = y.repeat(lanes);
            let got = match name {
                "mean" => mean_batch(&data, x.len(), &mut out),
                "weighted_mean" => weighted_mean_batch(&data, &other, x.len(), &mut out),
                _ => pearson_batch(&data, &other, x.len(), &mut out),
            };
            assert_eq!(got, Ok(()));
            for lane in &out {
                assert!(same(lane, &want), "{name}: {lane:?} vs {want:?}");
            }
            out.first().copied().unwrap_or(want).map(common::Out::Value)
        });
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
