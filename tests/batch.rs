//! Batch functions: each lane has the bits or the error of the scalar function.
mod common;
use ricemath_descriptive_stats::batch::{
    BatchError, batch_kernel, force_scalar_kernel, mean_batch, pearson_batch, weighted_mean_batch,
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

fn avx2_expected() -> bool {
    cfg!(all(
        feature = "simd",
        target_arch = "x86_64",
        feature = "std"
    )) && has_avx2()
}

#[cfg(target_arch = "x86_64")]
fn has_avx2() -> bool {
    std::is_x86_feature_detected!("avx2")
}

#[cfg(not(target_arch = "x86_64"))]
fn has_avx2() -> bool {
    false
}

/// Rows from a small generator: mixed signs and sizes, so sums need their compensation.
fn rows<T: Float>(seed: u64, count: usize) -> Vec<T> {
    let mut state = seed;
    (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let unit = f64::from(u32::try_from(state >> 40).unwrap()) / 16_777_216.0;
            let scale = [1.0, 1e-6, 1e6, 1e3][usize::try_from((state >> 20) & 3).unwrap()];
            T::from_f64((unit - 0.5) * scale)
        })
        .collect()
}

fn generated_rows_match_scalar<T: Float>() {
    for (lanes, row_len) in [(1, 5), (4, 9), (8, 1), (9, 33), (67, 2), (130, 17)] {
        let (x, y, w) = (
            rows::<T>(1, lanes * row_len),
            rows::<T>(2, lanes * row_len),
            rows::<T>(3, lanes * row_len),
        );
        let w: Vec<T> = w.iter().map(|v| v.abs()).collect();
        let mut out = vec![Ok(T::ZERO); lanes];
        mean_batch(&x, row_len, &mut out).unwrap();
        for (i, lane) in out.iter().enumerate() {
            assert!(same(
                lane,
                &mean(x.get(i * row_len..(i + 1) * row_len).unwrap())
            ));
        }
        weighted_mean_batch(&x, &w, row_len, &mut out).unwrap();
        for (i, lane) in out.iter().enumerate() {
            let r = i * row_len..(i + 1) * row_len;
            assert!(same(
                lane,
                &weighted_mean(x.get(r.clone()).unwrap(), w.get(r).unwrap())
            ));
        }
        pearson_batch(&x, &y, row_len, &mut out).unwrap();
        for (i, lane) in out.iter().enumerate() {
            let r = i * row_len..(i + 1) * row_len;
            assert!(same(
                lane,
                &pearson(x.get(r.clone()).unwrap(), y.get(r).unwrap())
            ));
        }
    }
}

#[test]
fn both_kernels_have_the_scalar_bits() {
    for forced in [false, true] {
        force_scalar_kernel(forced);
        let want = if forced || !avx2_expected() {
            "scalar"
        } else {
            "avx2"
        };
        assert_eq!(batch_kernel(), want);
        generated_rows_match_scalar::<f64>();
        generated_rows_match_scalar::<f32>();
        for lanes in [1, 5, 8, 65] {
            check_rows::<f64>(lanes);
            check_rows::<f32>(lanes);
        }
    }
    force_scalar_kernel(false);
}
