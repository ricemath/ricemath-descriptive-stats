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
| `mean_batch` | f32 | 64 | 0.012105 | 0.010184 | 0.003543 |
| `weighted_mean_batch` | f32 | 64 | 0.018311 | 0.017687 | 0.012677 |
| `pearson_batch` | f32 | 64 | 0.031760 | 0.026625 | 0.019170 |
| `mean_batch` | f32 | 1000 | 0.163806 | 0.139621 | 0.066891 |
| `weighted_mean_batch` | f32 | 1000 | 0.257902 | 0.333800 | 0.203428 |
| `pearson_batch` | f32 | 1000 | 0.505084 | 0.512488 | 0.411224 |
| `mean_batch` | f32 | 100000 | 18.504262 | 17.558664 | 7.498495 |
| `weighted_mean_batch` | f32 | 100000 | 32.992780 | 33.600581 | 23.525068 |
| `pearson_batch` | f32 | 100000 | 51.901282 | 52.002131 | 49.050653 |
| `mean_batch` | f64 | 64 | 0.011456 | 0.011187 | 0.006146 |
| `weighted_mean_batch` | f64 | 64 | 0.021015 | 0.021322 | 0.013721 |
| `pearson_batch` | f64 | 64 | 0.033627 | 0.034281 | 0.028898 |
| `mean_batch` | f64 | 1000 | 0.177432 | 0.172207 | 0.095251 |
| `weighted_mean_batch` | f64 | 1000 | 0.333503 | 0.341420 | 0.216104 |
| `pearson_batch` | f64 | 1000 | 0.561416 | 0.568153 | 0.457177 |
| `mean_batch` | f64 | 100000 | 18.531740 | 17.789886 | 9.774645 |
| `weighted_mean_batch` | f64 | 100000 | 33.694591 | 34.684002 | 22.610607 |
| `pearson_batch` | f64 | 100000 | 45.854308 | 50.136810 | 47.742050 |

SIMD does not give the same gain for every function or size.
The mean gains are larger than the Pearson gains in this run.
At 100,000 rows, f32 Pearson gains only about 6% over the scalar loop.
At that size, f64 Pearson is about 4% slower than the scalar loop.
Do not assume the vector width is the speed gain.
Measure your own row lengths and data. These inputs do not cover error fallbacks.
