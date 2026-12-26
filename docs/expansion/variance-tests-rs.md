# Variance tests (Rust)

Row `STATS-VARIANCE-TESTS-RS`. Module `variance_tests`; the functions are also at the crate root
(`Centre` and the result structs are in the module only). Rust only; later tasks port them.

## Signatures

```text
pub fn f_test_variances<T: Float>(x: &[T], y: &[T]) -> Result<FTestResult<T>, Error>
pub fn levene<T: Float>(groups: &[&[T]], centre: Centre<T>, work: &mut [T]) -> Result<LeveneResult<T>, Error>
pub fn brown_forsythe<T: Float>(groups: &[&[T]], work: &mut [T]) -> Result<LeveneResult<T>, Error>
pub fn bartlett<T: Float>(groups: &[&[T]]) -> Result<BartlettResult<T>, Error>
pub fn bartlett_from_summary<T: Float>(n: &[usize], variance: &[T]) -> Result<BartlettResult<T>, Error>
pub enum Centre<T> { Mean, Median, Trimmed(T) }
FTestResult { statistic, df1, df2, p_less, p_greater, p_two_sided }
LeveneResult { statistic, df1, df2, p }      BartlettResult { statistic, df, p }
```

`work` of `levene` holds the Z values: at least N elements (N = total number of values).
`Trimmed(fraction)` uses the `trimmed_mean` of the crate (k = floor(n fraction) cut at each end).

## Sources (read: via task STATS-VARIANCE-TESTS-RS, 2026-12-24)

- NIST/SEMATECH e-Handbook, section 1.3.5.10 (Levene), https://www.itl.nist.gov/div898/handbook/eda/section3/eda35a.htm
- NIST/SEMATECH e-Handbook, section 1.3.5.7 (Bartlett), https://www.itl.nist.gov/div898/handbook/eda/section3/eda357.htm
- The F test of two variances is a definition, not read from a source.
- Derived, not read: the links of the F and chi-square tails to the regularised incomplete beta and
  gamma functions. `tools/oracle/gen_variance_tests.py` confirms them first against the handbook
  values (t 0.975 with 326 df, chi-square 0.95 with 9 df, F 0.95 with (9, 90) and (2, 12) df, upper
  tail of F = 9.59 with (2, 12) df) and the property W = t^2 (k = 2, mean centre).
- `brown_forsythe` is the second name of the median form of `levene`. No draft in
  `docs/sverif/proposed/` named another function for this job.

## Accuracy (measured by `tests/variance_tests.rs`)

36 cases and more (k = 2 to 8, sizes 2 to 50, equal and unequal variances, four centres) against
exact fractions and mpmath at 50 digits: statistics within 1e-11 relative, p-values within 1e-9.

## Left out

- `_u` (uncertainty) forms: a test statistic of this kind has no useful first-order rule.
- `_f32` forms: the functions are generic, so `f32` calls exist.
- Check (a), NIST GEAR.DAT (Levene median W = 1.705910, Bartlett T = 20.78580): **open**.
  `docs/sources/` does not hold the file, and this run is offline. A later run can fetch it.
- The page check needs the new names in the `Not in this language:` lines of the language pages;
  they are added. `go/wilcoxon_test.go` needs no change: its module list has no `variance_tests`.

## Languages that have these functions now

Go, JavaScript and TypeScript, the Excel add-in (Office add-in only), C (`rm_stats_*`), Python, C#, Java and R have all of them. Ada has `f_test_variances`, `bartlett` and `bartlett_from_summary` but not `levene` and `brown_forsythe` yet. MATLAB and Octave have the F test only. The pages of Perl, Fortran and COBOL still list the names under `Not in this language:`; a later task adds them.
