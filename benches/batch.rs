//! Dependency-free batch timings. Run the ignored test in release mode with SIMD enabled.

use core::hint::black_box;
use core::time::Duration;
use std::io::{self, Write};
use std::time::Instant;

use ricemath_descriptive_stats::batch::{
    batch_kernel, force_scalar_kernel, mean_batch, pearson_batch, weighted_mean_batch,
};
use ricemath_descriptive_stats::{Error, Float, mean, pearson, weighted_mean};

const ROW_LEN: usize = 16;
type Lane<T> = Result<T, Error>;

#[derive(Clone, Copy)]
enum Function {
    Mean,
    WeightedMean,
    Pearson,
}

impl Function {
    fn name(self) -> &'static str {
        match self {
            Self::Mean => "mean_batch",
            Self::WeightedMean => "weighted_mean_batch",
            Self::Pearson => "pearson_batch",
        }
    }

    fn scalar<T: Float>(self, x: &[T], y: &[T], out: &mut [Lane<T>]) {
        for ((a, b), slot) in x
            .chunks_exact(ROW_LEN)
            .zip(y.chunks_exact(ROW_LEN))
            .zip(out)
        {
            *slot = match self {
                Self::Mean => mean(a),
                Self::WeightedMean => weighted_mean(a, b),
                Self::Pearson => pearson(a, b),
            };
        }
    }

    fn batch<T: Float>(self, x: &[T], y: &[T], out: &mut [Lane<T>]) {
        let result = match self {
            Self::Mean => mean_batch(x, ROW_LEN, out),
            Self::WeightedMean => weighted_mean_batch(x, y, ROW_LEN, out),
            Self::Pearson => pearson_batch(x, y, ROW_LEN, out),
        };
        assert_eq!(result, Ok(()));
    }
}

// Calibrate to at least 15 ms, then take the median of five equal-length samples.
fn elapsed_ms(mut run: impl FnMut()) -> f64 {
    let mut repeats = 1_u32;
    loop {
        let start = Instant::now();
        for _ in 0..repeats {
            run();
        }
        if start.elapsed() >= Duration::from_millis(15) {
            break;
        }
        repeats *= 2;
    }
    let mut samples = [0.0_f64; 5];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1000.0 / f64::from(repeats);
    }
    samples.sort_by(f64::total_cmp);
    samples[2]
}

fn same_bits<T: Float>(left: &[Lane<T>], right: &[Lane<T>]) {
    for (a, b) in left.iter().zip(right) {
        match (a, b) {
            (Ok(a), Ok(b)) => assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits()),
            _ => assert_eq!(a, b),
        }
    }
}

fn measure<T: Float>(kind: &str, report: &mut impl Write) -> io::Result<()> {
    for rows in [64, 1000, 100_000] {
        // Small integers are exact in both types. Each row has nonconstant positive data.
        let x: Vec<_> = (0..29_u32)
            .cycle()
            .take(rows * ROW_LEN)
            .map(|i| T::from_f64(f64::from(i) + 1.0))
            .collect();
        let y: Vec<_> = (0..31_u32)
            .map(|i| T::from_f64(f64::from((i * 7) % 31) + 1.0))
            .cycle()
            .take(x.len())
            .collect();
        let mut out = vec![Ok(T::ZERO); rows];
        for function in [Function::Mean, Function::WeightedMean, Function::Pearson] {
            function.scalar(&x, &y, &mut out);
            let expected = out.clone();
            let scalar = elapsed_ms(|| {
                function.scalar(black_box(&x), black_box(&y), black_box(&mut out));
                black_box(&out);
            });
            force_scalar_kernel(true);
            assert_eq!(batch_kernel(), "scalar");
            function.batch(&x, &y, &mut out);
            same_bits(&out, &expected);
            let batch = elapsed_ms(|| {
                function.batch(black_box(&x), black_box(&y), black_box(&mut out));
                black_box(&out);
            });
            force_scalar_kernel(false);
            assert_ne!(batch_kernel(), "scalar", "SIMD is unavailable");
            function.batch(&x, &y, &mut out);
            same_bits(&out, &expected);
            let simd = elapsed_ms(|| {
                function.batch(black_box(&x), black_box(&y), black_box(&mut out));
                black_box(&out);
            });
            writeln!(
                report,
                "| `{}` | {kind} | {rows} | {scalar:.6} | {batch:.6} | {simd:.6} |",
                function.name()
            )?;
        }
    }
    Ok(())
}

// Given release mode and an active SIMD kernel, when this benchmark runs, then each
// batch function has three timings at each size, with bit equality checked first.
#[test]
#[ignore = "manual release benchmark; requires feature simd and a supported processor"]
fn batch_timings() -> io::Result<()> {
    if cfg!(debug_assertions) {
        return Err(io::Error::other("use --release"));
    }
    force_scalar_kernel(false);
    assert_ne!(
        batch_kernel(),
        "scalar",
        "enable simd on a supported processor"
    );
    let mut report = io::stdout().lock();
    writeln!(report, "Kernel: {}", batch_kernel())?;
    writeln!(
        report,
        "| Function | Type | Rows | Scalar loop (ms) | Scalar batch (ms) | SIMD batch (ms) |"
    )?;
    writeln!(report, "|---|---|---:|---:|---:|---:|")?;
    measure::<f32>("f32", &mut report)?;
    measure::<f64>("f64", &mut report)
}
