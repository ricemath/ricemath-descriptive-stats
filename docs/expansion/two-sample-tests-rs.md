# Expansion note: ECDF tests (Rust, module `ecdf_tests`)

Source: none read. The equations come from the definitions in the task text; the methods
(Kolmogorov-Smirnov, Kuiper, Anderson-Darling) are cited by name with `read: none` and
`locator: missing`. No fitted constant is typed.

## New signatures (later tasks for other languages read these)

All are generic over `T: Float` (`f32`, `f64`); statistics and p-values have no unit.

```text
pub fn kolmogorov_sf<T: Float>(x: T) -> Result<T, Error>
pub fn kuiper_sf<T: Float>(x: T) -> Result<T, Error>
pub fn kolmogorov_exact_sf<T: Float>(n: usize, d: T, scratch: &mut [T]) -> Result<T, Error>
pub fn ks_one_sample_work_len(n: usize) -> usize
pub fn ks_one_sample<T: Float>(cdf_values: &mut [T], method: Method, scratch: &mut [T]) -> Result<TestResult<T>, Error>
pub fn ks_two_sample<T: Float>(x: &[T], y: &[T], method: Method, scratch: &mut [T]) -> Result<TestResult<T>, Error>
pub fn kuiper_one_sample<T: Float>(cdf_values: &mut [T]) -> Result<TestResult<T>, Error>
pub fn kuiper_two_sample<T: Float>(x: &[T], y: &[T], scratch: &mut [T]) -> Result<TestResult<T>, Error>
pub fn anderson_darling_sf<T: Float>(x: T, copies: usize) -> Result<T, Error>
pub fn anderson_darling_sf_at<T: Float>(x: T, copies: usize, c: T) -> Result<T, Error>
pub fn anderson_darling_one_sample<T: Float>(cdf_values: &mut [T]) -> Result<TestResult<T>, Error>
pub fn anderson_darling_k_sample<T: Float>(data: &[T], sizes: &[usize], scratch: &mut [T]) -> Result<AdKSampleResult<T>, Error>
pub struct AdKSampleResult<T> { statistic: T, mean: T, variance: T, p_value: T }
```

`kolmogorov_exact_sf`, `anderson_darling_sf_at` and `AdKSampleResult` are additions to the task
list: the first makes the exact law testable for a given `d`, the second lets a test move the
contour, the third carries the four values of the k-sample test.

Scratch lengths: `ks_one_sample` with `Exact` needs `3 (2k - 1)^2` with `k = floor(n D) + 1` (at most
`ks_one_sample_work_len(n)`); `Asymptotic` needs none. `ks_two_sample` needs `m + n`
(`Exact`: `m + 2 n + 1`). `kuiper_two_sample` needs `m + n`. `anderson_darling_k_sample` needs `2 N`.

Example (plain call first, option after it):

```rust
let r = ks_two_sample(&[1.0_f64, 2.0], &[3.0, 4.0], Method::Asymptotic, &mut [0.0; 4])?;
let r = ks_two_sample(&[1.0_f64, 2.0], &[3.0, 4.0], Method::Exact, &mut [0.0; 9])?;
```

## Measured accuracy

- `kolmogorov_sf`, `kuiper_sf`: the two forms agree to 1e-12 at x from 0.7 to 1.5 (test
  `kolmogorov_and_kuiper_forms_agree`).
- Exact one-sample law: agrees with the exact rational volume of the ordered values (oracle
  `tools/oracle/gen_ecdf_tests.py`, n = 2 to 6) to 1e-12 absolute. The error is absolute, not relative.
- `ks_two_sample` exact: equals full enumeration for m, n up to 6.
- `anderson_darling_sf`: agrees with an independent mpmath integral (long finite product with a
  bound for the rest; copies 1 and 3) to 1e-8 absolute; two contour positions agree to 1e-9 (and to a relative 1e-6 at x = 30). Valid range:
  `x` up to 700 (larger gives 0), `copies` 1 to 1000. The work is done in `f64`.
- `anderson_darling_k_sample`: mean and variance equal the enumerated values to 1e-12 for sizes
  (3,3), (2,4), (2,2,3), (1,2,3). The largest difference between the approximate p and the
  enumerated p for sizes (5,5) and (4,4,4; every 8th division) is printed by the test
  `anderson_darling_k_sample_approximation_error_is_small` (below 0.1 is asserted).

## Left out, with the reason

- `_u` / `_propagate` and `_f32` versions: the functions are generic over `f32` and `f64`. No useful
  first-order rule exists for a maximum over a step function, a p-value of a limit law or an
  exact count. The crate has no `docs/uncertainty-scope.md`.
- Other languages (`capi/`, Go, Python and others): later tasks.

## Languages

Have the two-sample tests now: C (`rm_stats_` exports for `double` and an `_f32` twin; a flag array is `uint8_t` with values 0 or 1, another value is an invalid input named by its argument), C#, Java, Python (the ctypes module; the pyo3 module takes the same functions from it) and R (`rm_` functions, `single = TRUE` for the `float` twin) and Perl (`Math::RiceMath::Stats`, `_f32` twin). Not yet in MATLAB and Octave: a later task.

Also: Go (`go/ecdf_tests.go`) and WebAssembly with JavaScript (`wasm/src/more.rs`, `wasm/js/stats.js`) have all the functions of this note. the Excel add-in (`excel/src/functions.ts`, ids `STATS.*`) has them as well. Fortran and COBOL have all the functions of this note. Ada does not have them yet.

The Excel XLL (`excel-xll/`) has all the functions of this note that `docs/excel.md` lists (`STATS.*`, names and arguments as in the guide). A range of flags must have the length of its values; a flag other than 0 or 1 is `#NUM!`. `STATS.KAPLAN_MEIER` returns a block of three columns: the first row has `steps`, `below_first` and its variance, then one row per step.
