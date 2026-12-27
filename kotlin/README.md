# Kotlin descriptive statistics

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds typical values, spread, ranks, correlations and test probabilities.
The package is `com.ricemath.descriptivestats.kotlin`. It is a thin layer over the Java classes of this library.
It does the calculations in the C library, not in Kotlin.

The package is for the desktop and server JVM, Java 22 or later. It does not run on Android.

## Install

Build the package from the source folder with `javac` and `kotlinc`. You need JDK 22 or later, `kotlinc`
and a copy of this repository. Run these steps in the copy:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/descriptivestats/*.java
kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/*.kt
```

Run your program with `-Dricemath.descriptive-stats.lib=/absolute/path/to/libricemath_descriptive_stats_capi.so`
and `--enable-native-access=ALL-UNNAMED`. Put `classes` and `kotlin-stdlib.jar` on the class path.
The native file is `libricemath_descriptive_stats_capi.dylib` on macOS and
`ricemath_descriptive_stats_capi.dll` on Windows.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.descriptivestats.kotlin.StatsException
import com.ricemath.descriptivestats.kotlin.mean
import com.ricemath.descriptivestats.kotlin.quantile

fun main() {
    val data = doubleArrayOf(4.0, 1.0, 3.0, 2.0)
    println("mean: " + mean(data))
    println("quantile: " + quantile(data = data, q = 0.75, kind = 6))
    try {
        mean(DoubleArray(0))
    } catch (error: StatsException) {
        println("${error.kind}: ${error.field}: ${error.reason}")
    }
}
```

Compile and run it on Linux (use `;` in the class path on Windows):

```sh
kotlinc -jvm-target 22 -cp classes -d classes Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib=/absolute/path/to/libricemath_descriptive_stats_capi.so -cp classes:/path/to/kotlin-stdlib.jar ExampleKt
```

Output:

```text
mean: 2.5
quantile: 3.25
INVALID_INPUT: data: has too few values
```

## Errors and memory

A failed calculation throws the unchecked `StatsException`.
Its `kind` is `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field` names the argument and `reason` explains the failure.
A call that fails leaves your arrays unchanged. Each call keeps no native memory after it ends.
Use `DoubleArray` or `FloatArray` for data and `LongArray` for counts.

## Results with a standard deviation

A result record has fields with names, for example `TestResult` has `statistic` and `pValue`.
A running object such as `ExponentialMoments` has the calls `variance()` and `standardDeviation()`.
The standard deviation is in the unit of your data. The variance is in the squared unit.
A sketch quantile has the field `value` and a note, `boundHolds`. When `boundHolds` is `false`, do not trust the
stated relative error for that value.

<!-- functions:begin -->
<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->