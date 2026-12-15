# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64 with AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Kernel: `avx2`. These measurements do not measure NEON.

Repeat from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture --test-threads=1
```

The program uses the Rust test harness. No benchmark dependency is needed.
It refuses debug mode and refuses to label a scalar fallback as SIMD.
The test is ignored during normal test runs. Run it with the command above.

Each output element is one row result. Each row has 16 input values.
The table covers 64, 1,000 and 100,000 output elements for each batch function.
Inputs are repeating small positive integers. Both input types use the same values.
Data and output buffers are allocated before timing. The input layout is row-major.
The same buffers are reused. The output is passed to `black_box` on each call.
The scalar loop writes each result to the output buffer, as the batch calls do.
The scalar batch uses `force_scalar_kernel(true)`. The SIMD batch uses `false`.
Kernel selection happens before timing. Each batch call still checks the selected kernel.
Each batch output is checked against the scalar loop by bits before timing.

Each path first runs until a sample takes at least 15 ms.
The program then takes five samples with that repeat count and uses their median.
Times below are milliseconds per complete call, including output writes and input checks.
The repeat command prints the table in this format.
These are elapsed times on a shared processor. Scheduling and clock speed affect them.

| Function | Type | Rows | Scalar loop (ms) | Scalar batch (ms) | SIMD batch (ms) |
|---|---|---:|---:|---:|---:|
| `mean_batch` | f32 | 64 | 0.014716 | 0.014569 | 0.005668 |
| `weighted_mean_batch` | f32 | 64 | 0.026181 | 0.029803 | 0.017055 |
| `pearson_batch` | f32 | 64 | 0.040804 | 0.037244 | 0.032849 |
| `mean_batch` | f32 | 1000 | 0.215364 | 0.224398 | 0.075971 |
| `weighted_mean_batch` | f32 | 1000 | 0.395292 | 0.358709 | 0.243496 |
| `pearson_batch` | f32 | 1000 | 0.514492 | 0.542087 | 0.392914 |
| `mean_batch` | f32 | 100000 | 12.873206 | 15.291777 | 6.924587 |
| `weighted_mean_batch` | f32 | 100000 | 33.211255 | 34.169389 | 20.373740 |
| `pearson_batch` | f32 | 100000 | 57.435880 | 45.536299 | 46.192745 |
| `mean_batch` | f64 | 64 | 0.016341 | 0.011383 | 0.005270 |
| `weighted_mean_batch` | f64 | 64 | 0.015237 | 0.016797 | 0.010380 |
| `pearson_batch` | f64 | 64 | 0.027936 | 0.042769 | 0.031082 |
| `mean_batch` | f64 | 1000 | 0.135853 | 0.171322 | 0.096293 |
| `weighted_mean_batch` | f64 | 1000 | 0.262834 | 0.284015 | 0.200873 |
| `pearson_batch` | f64 | 1000 | 0.535373 | 0.552777 | 0.460711 |
| `mean_batch` | f64 | 100000 | 18.924427 | 18.116470 | 9.840545 |
| `weighted_mean_batch` | f64 | 100000 | 32.456384 | 35.020436 | 22.889779 |
| `pearson_batch` | f64 | 100000 | 50.316426 | 53.936403 | 44.832067 |

SIMD does not give the same gain for every function or size.
Here, f32 Pearson at 100,000 rows is slightly slower than the scalar batch.
At 64 rows, f64 Pearson is slower than the scalar loop.
The mean gains are larger. Do not assume the vector width is the speed gain.
Measure your own row lengths and data. These inputs do not cover error fallbacks.
