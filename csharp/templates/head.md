# C# and .NET descriptive statistics

@@LANGUAGES@@

This library helps programs describe a set of numbers and compare two sets.
It finds typical values, spread, ranks, correlations and test probabilities.
The assembly is `RiceMath.DescriptiveStats`. The namespace is `RiceMath.DescriptiveStats`.
All calculations are in the static class `Stats`.

## Install

Use .NET 10 or later. Add the package. It has no other package dependency and no library to install:

```sh
dotnet add package RiceMath.DescriptiveStats
```

The package holds the C library for these platforms, in `runtimes/<rid>/native/`:
linux-x64, linux-arm64, osx-x64, osx-arm64 and win-x64.
The platform win-arm64 is not built, so the package has no library for it.
On win-arm64, build the native library yourself and name it with the environment variable below.

The assembly calls the native library `ricemath_descriptive_stats_capi`.
The loader looks for it in this order:

1. The file named by the environment variable `RICEMATH_DESCRIPTIVE_STATS_LIB`.
2. The library of the package, in `runtimes/<rid>/native/` or next to the assembly.
3. The system library search.

When none works, the error names the variable and the file name to expect:
`libricemath_descriptive_stats_capi.so` on Linux, `libricemath_descriptive_stats_capi.dylib` on macOS
and `ricemath_descriptive_stats_capi.dll` on Windows.

To build from the sources, build the native library and then the assembly:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
dotnet build csharp/src/RiceMath.DescriptiveStats.csproj
export RICEMATH_DESCRIPTIVE_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so"
```

## Complete example

```csharp
using System;
using RiceMath.DescriptiveStats;

double[] data = { 4, 1, 3, 2 };
Console.WriteLine("mean: " + Stats.Mean(data));
Console.WriteLine("quantile: " + Stats.Quantile(data, 0.75, 6));
try
{
    Stats.Mean(Array.Empty<double>());
}
catch (StatsException error)
{
    Console.WriteLine(error.Kind + ": " + error.Field + ": " + error.Reason);
}
```

Output:

```text
mean: 2.5
quantile: 3.25
InvalidInput: data: has too few values
```

## Example in F#

```fsharp
open RiceMath.DescriptiveStats

let data = [| 4.0; 1.0; 3.0; 2.0 |]
printfn "mean: %g" (Stats.Mean(data))
```

Output: `mean: 2.5`

## Example in Visual Basic

```vb
Imports RiceMath.DescriptiveStats

Module Example
    Sub Main()
        Dim data As Double() = {4, 1, 3, 2}
        Console.WriteLine("mean: " & Stats.Mean(data))
    End Sub
End Module
```

Output: `mean: 2.5`

## Errors and memory

A failed calculation throws a `StatsException`. No method returns a status code.
Its `Kind` is the enum `StatsErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic` or `UnknownError`.
`Field` names the argument and `Reason` explains the failure.
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` hold a value only when the library gives one; otherwise they are `null`.
The process keeps running after the exception, and a later call works as usual.
A table that does not hold four counts throws an `ArgumentException`.

Inputs are spans. A writable span (data that a call sorts, scratch, order and output buffers) is changed in place.
A `ReadOnlySpan` stays unchanged. Separate arrays can be used from different threads.
Synchronize access to arrays that a sorting or writing call shares.
Struct results are `readonly record struct` values: `TestResult(Statistic, PValue)` and `Interval(Lower, Upper)`;
the float forms are `TestResultF32` and `IntervalF32`.
The C library has no callback in its header, so no method takes a delegate.
Every function of the header has a method; no function is left out.

## Functions

The sections below give the inputs, units and results. `U` means the unit of your data.
Each method has a `float` overload with `float` spans and `float` scalar inputs.
The two Fisher methods that return a result for the float form are named `FisherExactF32` and `FisherConditionalOddsRatioF32`.
`SortValues` and `Rank` return `void` and update their spans.
Scratch lengths count elements, not bytes; initial contents do not matter.

Option inputs are zero-based integer codes:

- `kind`: 0 through 8 select quantile types 1 through 9.
- `bias`: 0 biased, 1 corrected.
- `alternative`: 0 two-sided, 1 less, 2 greater.
- Rank `method`: 0 average, 1 min, 2 max, 3 dense, 4 ordinal.
- Test `method`: 0 exact, 1 asymptotic.
- `zero`: 0 Wilcox, 1 Pratt, 2 split.
- `continuity`: 0 off, 1 on.

These codes replace the Rust enum names used in the input descriptions below.
NaN and infinity in data are rejected. Data counts must be below `2^24` for float
and `2^53` for double. See each method for its minimum length and scratch size.

<<<<<<< HEAD
Not in this language: abs, cohen_d, erfc, exp, floor, from_f64, from_number, generalized_kendall, generalized_kendall f_test_variances levene brown_forsythe bartlett bartlett_from_summary, hedges_g, is_finite, is_nan, kaplan_meier, kaplan_meier_at, kaplan_meier_interval, kaplan_meier_mean, kaplan_meier_quantile, ln, ln_gamma, logrank_test, max, min, mul_add, number, sqrt, t_test_one_sample, t_test_one_sample_from_summary, t_test_paired, t_test_two_sample, t_test_two_sample_from_summary, to_f64, total_cmp, chi_square_independence, expected_counts, chi_square_gof, chi_square_gof_uniform, g_test_gof, g_test_independence, cramers_v, phi_coefficient, mcnemar, f_test_variances, levene, brown_forsythe, bartlett, bartlett_from_summary
=======
Not in this language: from_number, number, from_f64, to_f64, abs, min, max, floor, mul_add, sqrt, exp, ln, ln_gamma, erfc, total_cmp, is_nan, is_finite, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall, p_adjust, reject, f_test_variances, levene, brown_forsythe, bartlett, bartlett_from_summary, chi_square_independence, expected_counts, chi_square_gof, chi_square_gof_uniform, g_test_gof, g_test_independence, cramers_v, phi_coefficient, mcnemar
>>>>>>> origin/dev-001

