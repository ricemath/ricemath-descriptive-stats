# ricemath-descriptive-stats, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

This page covers the Go package `stats`. It works with `float32` and `float64` values, and it is a port of the Rust crate of this repository.

## Install

Install it with `go get ricemath.com/descriptive-stats@v0.1.2`, which works from the module proxy. To build from a checkout instead, see the Install section. The module needs Go 1.24 or later. It uses the standard library only, so it needs no cgo and no other module. It builds on every platform that Go supports.

```sh
git clone https://github.com/ricemath/ricemath-descriptive-stats.git
cd ricemath-descriptive-stats/go
go build ./...
```

To use the package in your own program, add these two lines to the `go.mod` of your program. Replace the path with the path of your checkout.

```text
require ricemath.com/descriptive-stats v0.0.0
replace ricemath.com/descriptive-stats => /path/to/ricemath-descriptive-stats/go
```

Import line:

```text
import stats "ricemath.com/descriptive-stats"
```

## Quick start

This program finds a correlation and its p-value for two samples. A correlation is a number that shows how two measurements vary together.

```go
package main

import (
	"fmt"

	stats "ricemath.com/descriptive-stats"
)

func main() {
	x := []float64{
		-0.39530128240585327, 0.26391488313674927, 0.6071282625198364, -0.9721598029136658, 0.7676642537117004, 0.2550581097602844,
		0.7829798460006714, 0.27241823077201843, 1.1620081663131714, -0.937756359577179, 1.776099681854248, 1.2023898363113403,
		-0.5999578237533569, 0.660166323184967, 0.44476738572120667, -1.7457635402679443, 0.5952162742614746, -0.5853990912437439,
		-0.250013530254364, -0.6023864150047302, -0.42808401584625244, 0.0717347040772438, 0.09671912342309952, -1.5591518878936768,
		-0.2687060236930847, -1.344811201095581, -1.2707778215408325, -0.3469536006450653, 0.85530024766922, 0.6308565139770508,
	}
	y := []float64{
		0.49013540148735046, 0.7594662308692932, 0.34384626150131226, -0.06129136681556702, -0.06016438826918602, -1.3105590343475342,
		1.812596321105957, 0.5447421073913574, -0.9558735489845276, -1.4098023176193237, 0.5700021386146545, 0.9946807622909546,
		0.7015629410743713, 0.6422221064567566, -0.07952376455068588, -0.6735675930976868, 0.17939326167106628, -0.2049458771944046,
		-0.6829856634140015, -1.3268793821334839, 0.7696764469146729, -0.21291859447956085, 0.15266327559947968, -1.4161341190338135,
		-0.5971211194992065, -1.089847207069397, -0.2360946536064148, 0.7666617035865784, 0.9473245143890381, -0.06459420919418335,
	}
	result, err := stats.PearsonTest(x, y, stats.AlternativeTwoSided)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("r=%.10g p=%.10g\n", result.Statistic, result.PValue)
}
```

```text
r=0.5002030369 p=0.004879784849
```

This program shows an error. `Mean` of an empty slice fails, and the program tests the error three ways.

```go
package main

import (
	"errors"
	"fmt"

	stats "ricemath.com/descriptive-stats"
)

func main() {
	_, err := stats.Mean([]float64{})
	var bad *stats.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println("argument:", bad.Name)
		fmt.Println("reason:", bad.Reason)
	}
	fmt.Println("invalid input:", errors.Is(err, stats.ErrInvalidInput))
	fmt.Println("no value:", errors.Is(err, stats.ErrNoValue))
	fmt.Println("text:", err)
}
```

```text
argument: data
reason: has too few values
invalid input: true
no value: false
text: invalid input data: has too few values
```

## Functions

Each name in the index links to its section. Every function takes slices of `float32` or `float64` and returns a value of the same type, with an `error` as the last result.

| Function | What it gives |
|---|---|
| [`DescribeSample`](#describesample) | Whole-task record; see the result fields below |
| [`CompareTwoGroups`](#comparetwogroups) | Whole-task record; see the result fields below |
| [`ComparePaired`](#comparepaired) | Whole-task record; see the result fields below |
| [`SortValues`](#sortvalues) | U; sorts in place, empty input allowed |
| [`Median`](#median) | U; sorts in place |
| [`Rank`](#rank) | 1; writes out, needs n order indexes and n output values |
| [`Quantile`](#quantile) | U; sorts in place, types 1–9 |
| [`QuantileSorted`](#quantilesorted) | U; checks ascending input |
| [`Iqr`](#iqr) | U; sorts in place |
| [`WeightedQuantile`](#weightedquantile) | U; sorts data and weights together |
| [`WeightedQuantileSorted`](#weightedquantilesorted) | U; checks ascending input |
| [`WeightedMedian`](#weightedmedian) | U; weighted quantile at 1/2, sorts both slices |
| [`Mean`](#mean) | U; corrected two-pass mean |
| [`Variance`](#variance) | U²; biased or corrected |
| [`Skewness`](#skewness) | 1; biased or corrected |
| [`Kurtosis`](#kurtosis) | 1; excess kurtosis, biased or corrected |
| [`WeightedMean`](#weightedmean) | U; nonnegative weights with positive finite sum |
| [`WeightedVariance`](#weightedvariance) | U²; denominator W = sum of weights |
| [`WeightedVarianceFrequency`](#weightedvariancefrequency) | U²; denominator W − 1 |
| [`WeightedVarianceReliability`](#weightedvariancereliability) | U²; denominator W − sum(w²)/W |
| [`TrimmedMean`](#trimmedmean) | U; sorts in place, cut proportion in [0, 1/2) |
| [`WinsorizedMean`](#winsorizedmean) | U; sorts in place, replaces tails for calculation |
| [`HodgesLehmann`](#hodgeslehmann) | U; Walsh median, scratch n(n+1)/2 |
| [`HodgesLehmannShift`](#hodgeslehmannshift) | U; median of x−y, scratch len(x)*len(y) |
| [`Mad`](#mad) | U; sorts data, scratch n |
| [`MadNormal`](#madnormal) | U; normal-consistent MAD, sorts data, scratch n |
| [`Sn`](#sn) | U; scratch 2n, asymptotic constant |
| [`Qn`](#qn) | U; scratch n(n−1)/2, asymptotic constant |
| [`MannWhitney`](#mannwhitney) | 1; U of x and p-value |
| [`RatioOfMeans`](#ratio-of-means-functions) | `RatioResult`; limits of mean(x)/mean(y); an absent limit is NaN |
| [`RatioOfMeansFromSummary`](#ratio-of-means-functions) | `RatioResult`; the same from mean, sd and count |
| [`RatioOfMeansPaired`](#ratio-of-means-functions) | `RatioResult`; the same for paired samples |
| [`TTestOneSample`](#ttestonesample) | `TTestResult`; statistic, df, three p-values, estimate, standard error and interval |
| [`TTestTwoSample`](#ttesttwosample) | `TTestResult`; `VariancesPooled` or `VariancesWelch` |
| [`TTestPaired`](#ttestpaired) | `TTestResult`; test of x - y against 0 |
| [`TTestOneSampleFromSummary`](#ttestonesamplefromsummary) | `TTestResult`; from mean, sd and count |
| [`TTestTwoSampleFromSummary`](#ttesttwosamplefromsummary) | `TTestResult`; from mean, sd and count of each group |
| [`CohenD`](#cohend) | 1; standardized mean difference |
| [`HedgesG`](#hedgesg) | 1; Cohen's d with the small-sample correction |
| [`AnovaOneWay`](#anovaoneway) | `AnovaResult`; sums of squares, df, F, p-value, eta and omega squared |
| [`AnovaOneWayFromSummary`](#anovaonewayfromsummary) | `AnovaResult`; from count, mean and sd of each group |
| [`KruskalWallis`](#kruskalwallis) | `KruskalWallisResult`; H, df, p-value, tie correction; scratch 2N and order N |
| [`FTestVariances`](#ftestvariances) | `FTestResult`; F and three p-values |
| [`Levene`](#levene) | `LeveneResult`; `Centre` picks mean, median or trimmed mean; work N |
| [`BrownForsythe`](#brownforsythe) | `LeveneResult`; Levene with the median; work N |
| [`Bartlett`](#bartlett) | `BartlettResult`; statistic, df, p-value |
| [`BartlettFromSummary`](#bartlettfromsummary) | `BartlettResult`; from count and variance of each group |
| [`Wilcoxon`](#wilcoxon) | 1; positive rank sum T+ and p-value |
| [`FisherExact`](#fisherexact) | 1; sample odds ratio and p-value of a 2×2 uint64 table |
| [`FisherConditionalOddsRatio`](#fisherconditionaloddsratio) | 1; conditional odds estimate |
| [`FisherOddsRatioInterval`](#fisheroddsratiointerval) | 1; conditional odds confidence bounds |
| [`ChiSquareIndependence`](#chisquareindependence) | 1; Check whether the rows and the columns of a table of counts are independent |
| [`ExpectedCounts`](#expectedcounts) | 1; Compute the counts that a table would hold if its rows and columns were independent |
| [`ChiSquareGof`](#chisquaregof) | 1; Check whether counts in classes match the counts that you expected |
| [`ChiSquareGofUniform`](#chisquaregofuniform) | 1; Check whether counts in classes are spread evenly |
| [`GTestGof`](#gtestgof) | 1; Check whether counts in classes match the counts that you expected, with the likelihood-ratio form |
| [`GTestIndependence`](#gtestindependence) | 1; Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form |
| [`CramersV`](#cramersv) | 1; Measure how strongly the rows and the columns of a table of counts are associated |
| [`PhiCoefficient`](#phicoefficient) | 1; Measure the association of two yes/no variables, with a sign |
| [`McNemar`](#mcnemar) | 1; Check whether paired yes/no results changed in one direction more than in the other |
| [`PAdjust`](#padjust) | 1; Correct many p-values at once, so that false findings stay under control |
| [`Reject`](#reject) | 1; Decide which tests stay significant after the correction, at a level you choose |
| [`Pearson`](#pearson) | 1; coefficient |
| [`PearsonTest`](#pearsontest) | 1; coefficient and Student-t p-value |
| [`Spearman`](#spearman) | 1; coefficient, scratch 3n |
| [`SpearmanTest`](#spearmantest) | 1; coefficient and asymptotic Student-t p-value, scratch 3n |
| [`KendallTauB`](#kendalltaub) | 1; quadratic pair counting |
| [`KendallTauBMerge`](#kendalltaubmerge) | 1; O(n log n), scratch 3n |

### Common input rules

- Data values must be finite. A finite number is neither infinity nor NaN.
- A data array must have fewer than 2^24 values for single precision and fewer than 2^53 values for double precision. Each function section gives its minimum length.
- `n` is the number of data values. `U` is the unit of your data. Option inputs have no unit.
- A scratch array is work space that the function may overwrite. Its length counts elements. Its first contents do not matter.
- A broken rule gives an invalid-input error. Valid inputs with no finite result give a no-value error. The two Fisher odds results may be infinite or NaN without an error.

### `SortValues`

**In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

**Call:** `func SortValues[T Float](data []T) error`. For single precision, pass `float32` slices.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | zero or more finite values, subject to the common count limit |

**Result:** No value except the error. No value; it sorts `data` in place, with negative zero before positive zero.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
data := []float64{9, 1, 5, 3, 7}
if err := stats.SortValues(data); err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Println(data)
```

```text
[1 3 5 7 9]
```


**Method:** Check the input, then sort by the total order of floating-point values.

### `Median`

**In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

**Call:** `func Median[T Float](data []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The median in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Median([]float64{9, 1, 5, 3, 7})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5
```


**Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### `Rank`

**In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

**Call:** `func Rank[T Float](data []T, method TieMethod, order []int, out []T) error`. For single precision, pass `float32` slices.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `method` | `TieMethod` | none | unit-free `TieMethodAverage`, `Min`, `Max`, `Dense` or `Ordinal` | common input rules |
| `order` | `[]int` | none | writable index storage, at least n elements | no unit |
| `out` | `[]T` | none | writable rank storage, at least n elements | no unit |

**Result:** No value except the error. No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Either output buffer is too short. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
data := []float64{9, 1, 5, 3, 7}
order := make([]int, len(data))
out := make([]float64, len(data))
err := stats.Rank(data, stats.TieMethodAverage, order, out)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Println(out)
```

```text
[5 1 3 2 4]
```


**Method:** Sort input positions and assign ranks to each group of equal values.

### `Quantile`

**In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

**Call:** `func Quantile[T Float](data []T, p T, kind QuantileType) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |
| `kind` | `QuantileType` | none | a unit-free quantile rule, `Type1` through `Type9` | common input rules |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A quantile in U. It sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The probability is invalid. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Quantile([]float64{9, 1, 5, 3, 7}, 0.25, stats.QuantileTypeType7)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
3
```


**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `QuantileSorted`

**In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

**Call:** `func QuantileSorted[T Float](sorted []T, p T, kind QuantileType) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | `[]T` | U | values in U | at least one finite value, subject to the common count limit. Values must be in increasing order |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |
| `kind` | `QuantileType` | none | a unit-free quantile rule, `Type1` through `Type9` | common input rules |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A quantile in U. The input stays unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The probability is invalid. The input is not in increasing order. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.QuantileSorted([]float64{1, 3, 5, 7, 9}, 0.25, stats.QuantileTypeType7)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
3
```


**Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `Iqr`

**In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

**Call:** `func Iqr[T Float](data []T, kind QuantileType) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `kind` | `QuantileType` | none | a unit-free quantile rule, `Type1` through `Type9` | common input rules |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The interquartile range in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Iqr([]float64{9, 1, 5, 3, 7}, stats.QuantileTypeType7)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
4
```


**Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### `WeightedQuantile`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `func WeightedQuantile[T Float](data []T, weights []T, p T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `[]T` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). A weight rule is broken. The probability is invalid. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WeightedQuantile([]float64{9, 1, 5, 3, 7}, []float64{1, 2, 3, 4, 5}, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5
```


**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `WeightedQuantileSorted`

**In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

**Call:** `func WeightedQuantileSorted[T Float](sorted []T, weights []T, p T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sorted` | `[]T` | U | values in U | at least one finite value, subject to the common count limit. Values must be in increasing order |
| `weights` | `[]T` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |
| `p` | `T` | none | a unit-free fraction | finite and in [0, 1] |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). A weight rule is broken. The probability is invalid. Values are not sorted. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WeightedQuantileSorted([]float64{1, 3, 5, 7, 9}, []float64{1, 2, 3, 4, 5}, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
7
```


**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `WeightedMedian`

**In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

**Call:** `func WeightedMedian[T Float](data []T, weights []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `[]T` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). A weight rule is broken. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WeightedMedian([]float64{9, 1, 5, 3, 7}, []float64{1, 2, 3, 4, 5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5
```


**Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### `Mean`

**In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

**Call:** `func Mean[T Float](data []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The arithmetic mean in U; data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Mean([]float64{9, 1, 5, 3, 7})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5
```


**Method:** Sum with rounding compensation and correct the mean in a second pass.

### `Variance`

**In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

**Call:** `func Variance[T Float](data []T, bias Bias) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 2 values are required |
| `bias` | `Bias` | none | the unit-free choice `Biased` or `Corrected` | common input rules |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The variance in U squared; constant data give zero. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Variance([]float64{9, 1, 5, 3, 7}, stats.BiasCorrected)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
10
```


**Method:** Use corrected two-pass squared distances from the mean.

### `Skewness`

**In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

**Call:** `func Skewness[T Float](data []T, bias Bias) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 3 values are required |
| `bias` | `Bias` | none | the unit-free choice `Biased` or `Corrected` | common input rules |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. Zero spread prevents this result. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Skewness([]float64{9, 1, 5, 3, 7}, stats.BiasBiased)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
0
```


**Method:** Use scaled third and second moments, with the selected bias adjustment.

### `Kurtosis`

**In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

**Call:** `func Kurtosis[T Float](data []T, bias Bias) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit. With `Corrected`, at least 4 values are required |
| `bias` | `Bias` | none | the unit-free choice `Biased` or `Corrected` | common input rules |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. Zero spread prevents this result. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Kurtosis([]float64{9, 1, 5, 3, 7}, stats.BiasCorrected)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
-1.2
```


**Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### `WeightedMean`

**In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

**Call:** `func WeightedMean[T Float](data, weights []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `[]T` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The weighted mean in U. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WeightedMean([]float64{9, 1, 5, 3, 7}, []float64{1, 2, 3, 4, 5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
4.86667
```


**Method:** Use compensated weighted sums and a second correction pass.

### `WeightedVariance`

**In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

**Call:** `func WeightedVariance[T Float](data, weights []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `[]T` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The weighted variance in U squared. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WeightedVariance([]float64{9, 1, 5, 3, 7}, []float64{1, 2, 3, 4, 5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5.58222
```


**Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### `WeightedVarianceFrequency`

**In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

**Call:** `func WeightedVarianceFrequency[T Float](data, weights []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `[]T` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The weighted variance in U squared. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. The total weight is at most one. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WeightedVarianceFrequency([]float64{9, 1, 5, 3, 7}, []float64{1, 2, 3, 4, 5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5.98095
```


**Method:** Divide weighted squared distances by the total weight minus one.

### `WeightedVarianceReliability`

**In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

**Call:** `func WeightedVarianceReliability[T Float](data, weights []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `weights` | `[]T` | none | unit-free contributions, one per data value | finite and nonnegative, with a positive finite sum |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The weighted variance in U squared. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WeightedVarianceReliability([]float64{9, 1, 5, 3, 7}, []float64{1, 2, 3, 4, 5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
7.38824
```


**Method:** Adjust the weighted variance denominator using the sum of squared weights.

### `TrimmedMean`

**In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

**Call:** `func TrimmedMean[T Float](data []T, proportion T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `proportion` | `T` | none | unit-free fraction to cut from each end | finite, at least 0 and below 0.5 |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A mean in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The cut proportion is invalid. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.TrimmedMean([]float64{9, 1, 5, 3, 7}, 0.2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5
```


**Method:** Sort and remove the chosen count at each end before averaging.

### `WinsorizedMean`

**In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

**Call:** `func WinsorizedMean[T Float](data []T, proportion T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `proportion` | `T` | none | unit-free fraction to cut from each end | finite, at least 0 and below 0.5 |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A mean in U; it sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The cut proportion is invalid. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.WinsorizedMean([]float64{9, 1, 5, 3, 7}, 0.2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5
```


**Method:** Sort and replace each tail value by the nearest retained value before averaging.

### `HodgesLehmann`

**In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

**Call:** `func HodgesLehmann[T Float](data []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | `[]T` | U | writable storage in U | at least n * (n + 1) / 2 elements |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The pair count overflows or reaches the common count limit, or scratch is too short. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.HodgesLehmann([]float64{9, 1, 5, 3, 7}, make([]float64, 15))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
5
```


**Method:** Build all pair midpoints in scratch and take their median.

### `HodgesLehmannShift`

**In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

**Call:** `func HodgesLehmannShift[T Float](x []T, y []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | nonempty finite samples in the same unit U, under the common count limit | common input rules |
| `y` | `[]T` | U | nonempty finite samples in the same unit U, under the common count limit | common input rules |
| `scratch` | `[]T` | U | writable storage in U | at least x.len() * y.len() elements |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The difference count overflows or reaches the common count limit, a difference is nonfinite, or scratch is too short. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.HodgesLehmannShift([]float64{9, 1, 5, 3, 7}, []float64{2, 4, 6, 8}, make([]float64, 20))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
0
```


**Method:** Form all cross-sample differences and take their median.

### `Mad`

**In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

**Call:** `func Mad[T Float](data []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | `[]T` | U | writable storage in U | at least n elements |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A nonnegative spread in U. It sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Mad([]float64{9, 1, 5, 3, 7}, make([]float64, 5))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
2
```


**Method:** Take the median of absolute distances from the sample median.

### `MadNormal`

**In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

**Call:** `func MadNormal[T Float](data []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least one finite value, subject to the common count limit |
| `scratch` | `[]T` | U | writable storage in U | at least n elements |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A nonnegative spread in U. It sorts `data` in place.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.MadNormal([]float64{9, 1, 5, 3, 7}, make([]float64, 5))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
2.9652
```


**Method:** Multiply the median absolute deviation by MAD_NORMAL.

### `Sn`

**In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

**Call:** `func Sn[T Float](data []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least two finite value, subject to the common count limit |
| `scratch` | `[]T` | U | writable storage in U | at least 2 * n elements |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Sn([]float64{9, 1, 5, 3, 7}, make([]float64, 10))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
2.3852
```


**Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### `Qn`

**In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

**Call:** `func Qn[T Float](data []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | values in U | at least two finite value, subject to the common count limit |
| `scratch` | `[]T` | U | writable storage in U | at least n * (n - 1) / 2 elements |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The calculated result is not finite. The scratch size overflows or scratch is too short. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Qn([]float64{9, 1, 5, 3, 7}, make([]float64, 10))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
4.43829
```


**Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### Ratio of means functions

`RatioOfMeans(x, y, v, confidence)`, `RatioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, v, confidence)` and `RatioOfMeansPaired(x, y, confidence)` give honest limits for mean(x) / mean(y). `v` is `VariancesPooled` or `VariancesWelch`. Each returns a `RatioResult[T]` (`Ratio`, `DF`, `TQuantile`, `Kind`, `Lower`, `Upper`) and an error.

A limit that does not exist is NaN. `Kind` names the shape: `RatioBounded`, `RatioOutside`, `RatioAtMost` (no `Lower`), `RatioAtLeast` (no `Upper`) or `RatioUnlimited` (neither). `HasLower()` and `HasUpper()` tell if a limit is a number.

### `TTestOneSample`

**In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

**Call:** `func TTestOneSample[T Float](x []T, mu0, confidence T) (TTestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see the call | U or none | finite measurements, at least 2, under the common count limit. | common input rules |
| `mu0` | see the call | U or none | the mean that the null hypothesis states; finite. | common input rules |
| `confidence` | see the call | U or none | the level of the interval: finite, above 0 and below 1. | common input rules |

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean.

**Errors:** `x` has fewer than 2 values or a value that is not finite (name `x`). `mu0` is not finite (name `mu0`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All values of `x` are equal, so the statistic is not defined (`NoValue`). An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.TTestOneSample([]float64{4.8, 5.1, 5.3, 4.9, 5.2, 5.0}, 5.0, 0.95)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("t = %.4f\ndf = %.4f\np = %.4f\n", r.Statistic, r.DF, r.PTwoSided)
```

```text
t = 0.6547
df = 5.0000
p = 0.5416
```

**Method:** t = (mean - mu0) / (s / sqrt(n)) with s the sample standard deviation (divisor n - 1) and df = n - 1. The p-values come from the Student t distribution; the interval is the mean plus and minus the t quantile at (1 + confidence) / 2 times s / sqrt(n).

### `TTestTwoSample`

**In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

**Call:** `func TTestTwoSample[T Float](x, y []T, v Variances, confidence T) (TTestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see the call | U or none | finite values of the first group, at least 2. | common input rules |
| `y` | see the call | U or none | finite values of the second group, at least 2. | common input rules |
| `variances` | see the call | U or none | `Pooled` for equal variances, `Welch` for unequal variances. | common input rules |
| `confidence` | see the call | U or none | the level of the interval: finite, above 0 and below 1. | common input rules |

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is mean(x) - mean(y). `df` is a float; the Welch value is not a whole number in general.

**Errors:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both groups have zero variance, so the statistic is not defined (`NoValue`). An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.TTestTwoSample([]float64{4.8, 5.1, 5.3, 4.9, 5.2, 5.0}, []float64{5.6, 5.9, 5.4, 6.1, 5.8, 6.0}, stats.VariancesWelch, 0.95)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("t = %.4f\ndf = %.4f\np = %.4f\n", r.Statistic, r.DF, r.PTwoSided)
```

```text
t = -5.7242
df = 9.0691
p = 0.0003
```

**Method:** Welch: t = (m1 - m2) / sqrt(s1^2/n1 + s2^2/n2) with the Welch-Satterthwaite degrees of freedom. Pooled: sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2) / (n1 + n2 - 2), t = (m1 - m2) / (sp sqrt(1/n1 + 1/n2)), df = n1 + n2 - 2. Source: NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.3.

### `TTestPaired`

**In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

**Call:** `func TTestPaired[T Float](x, y []T, confidence T) (TTestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see the call | U or none | finite values, at least 2. | common input rules |
| `y` | see the call | U or none | finite values with the length of `x`. | common input rules |
| `confidence` | see the call | U or none | the level of the interval: finite, above 0 and below 1. | common input rules |

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean of x_i - y_i.

**Errors:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All differences are equal (`NoValue`). An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.TTestPaired([]float64{5.6, 5.9, 5.4, 6.1, 5.8, 6.0}, []float64{4.8, 5.1, 5.3, 4.9, 5.2, 5.0}, 0.95)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("t = %.4f\ndf = %.4f\np = %.4f\n", r.Statistic, r.DF, r.PTwoSided)
```

```text
t = 4.8581
df = 5.0000
p = 0.0046
```

**Method:** The one-sample test of the differences x_i - y_i against 0.

### `TTestOneSampleFromSummary`

**In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

**Call:** `func TTestOneSampleFromSummary[T Float](mean, sd T, n int, mu0, confidence T) (TTestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean` | see the call | U or none | the sample mean; finite. | common input rules |
| `sd` | see the call | U or none | the sample standard deviation with divisor n - 1; finite, not negative. | common input rules |
| `n` | see the call | U or none | the count, at least 2. | common input rules |
| `mu0` | see the call | U or none | the mean that the null hypothesis states; finite. | common input rules |
| `confidence` | see the call | U or none | the level of the interval: finite, above 0 and below 1. | common input rules |

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

**Errors:** `mean`, `sd` or `mu0` is not finite, or `sd` is negative (names `mean`, `sd`, `mu0`). `n` is below 2 (name `n`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). `sd` is 0 (`NoValue`). An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.TTestOneSampleFromSummary[float64](5.08, 0.19, 6, 5.0, 0.95)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("t = %.4f\ndf = %.4f\np = %.4f\n", r.Statistic, r.DF, r.PTwoSided)
```

```text
t = 1.0314
df = 5.0000
p = 0.3497
```

**Method:** The formulas of `t_test_one_sample` with the given mean, standard deviation and count.

### `TTestTwoSampleFromSummary`

**In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

**Call:** `func TTestTwoSampleFromSummary[T Float](mean1, sd1 T, n1 int, mean2, sd2 T, n2 int, v Variances, confidence T) (TTestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `mean1` | see the call | U or none | mean of the first group; finite. | common input rules |
| `sd1` | see the call | U or none | standard deviation (divisor n - 1) of the first group; finite, not negative. | common input rules |
| `n1` | see the call | U or none | count of the first group, at least 2. | common input rules |
| `mean2` | see the call | U or none | mean of the second group; finite. | common input rules |
| `sd2` | see the call | U or none | standard deviation of the second group; finite, not negative. | common input rules |
| `n2` | see the call | U or none | count of the second group, at least 2. | common input rules |
| `variances` | see the call | U or none | `Pooled` or `Welch`. | common input rules |
| `confidence` | see the call | U or none | the level of the interval: finite, above 0 and below 1. | common input rules |

**Result:** A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

**Errors:** A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both standard deviations are 0 (`NoValue`). An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.TTestTwoSampleFromSummary[float64](5.08, 0.19, 6, 5.80, 0.25, 6, stats.VariancesPooled, 0.95)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("t = %.4f\ndf = %.4f\np = %.4f\n", r.Statistic, r.DF, r.PTwoSided)
```

```text
t = -5.6166
df = 10.0000
p = 0.0002
```

**Method:** The formulas of `t_test_two_sample` with the given summary numbers.

### `CohenD`

**In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

**Call:** `func CohenD[T Float](x, y []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see the call | U or none | finite values of the first group, at least 2. | common input rules |
| `y` | see the call | U or none | finite values of the second group, at least 2. | common input rules |

**Result:** Cohen's d, unit-free: (mean(x) - mean(y)) / sp with the pooled standard deviation sp. This is a definition in common use; it was not read from a source.

**Errors:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
d, err := stats.CohenD([]float64{4.8, 5.1, 5.3, 4.9, 5.2, 5.0}, []float64{5.6, 5.9, 5.4, 6.1, 5.8, 6.0})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("d = %.4f\n", d)
```

```text
d = -3.3049
```

**Method:** (m1 - m2) / sp with sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2) / (n1 + n2 - 2).

### `HedgesG`

**In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

**Call:** `func HedgesG[T Float](x, y []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see the call | U or none | finite values of the first group, at least 2. | common input rules |
| `y` | see the call | U or none | finite values of the second group, at least 2. | common input rules |

**Result:** Hedges' g, unit-free: `cohen_d` times (1 - 3 / (4 (n1 + n2) - 9)). This is a definition in common use; it was not read from a source.

**Errors:** `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`). An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
g, err := stats.HedgesG([]float64{4.8, 5.1, 5.3, 4.9, 5.2, 5.0}, []float64{5.6, 5.9, 5.4, 6.1, 5.8, 6.0})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("g = %.4f\n", g)
```

```text
g = -3.0507
```

**Method:** cohen_d * (1 - 3 / (4 (n1 + n2) - 9)).

### `AnovaOneWay`

**In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

**Call:** `func AnovaOneWay[T Float](groups [][]T) (AnovaResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | see the call | U or none | a slice of k slices; unit U; k at least 2, each group at least one finite value, and the total count N above k. | common input rules |

**Result:** An `AnovaResult`: `ss_between`, `ss_within` and `ss_total` in U squared; `df_between` = k - 1 and `df_within` = N - k; `ms_between`, `ms_within`, `f`, `p_value` in [0, 1], `eta_squared` and `omega_squared`, all unit-free except the sums and mean squares. When the within variance is zero and the means differ, `f` is infinity and `p_value` is 0. Inputs stay unchanged. The p-value is computed in `f64`.

**Errors:** A group count below 2, an empty group, a value that is not finite, or N not above k gives an input error named `groups`. All values equal gives a no-value error. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.AnovaOneWay([][]float64{{6.9, 5.4, 5.8, 4.6, 4.0}, {8.3, 6.8, 7.8, 9.2, 6.5}, {8.0, 10.5, 8.1, 6.9, 9.3}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("F = %.4f\np = %.5f\n", r.F, r.PValue)
```

```text
F = 9.5911
p = 0.00325
```

**Method:** Shift the data by one of their values, sum the mean-centred squares in two passes, and take the upper F tail.

### `AnovaOneWayFromSummary`

**In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

**Call:** `func AnovaOneWayFromSummary[T Float](n []int, mean, sd []T) (AnovaResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | see the call | U or none | group counts, at least 2 groups, each at least 1, total above k. | common input rules |
| `mean` | see the call | U or none | group averages in U, finite, one for each group. | common input rules |
| `sd` | see the call | U or none | group sample standard deviations in U, finite and at least 0, one for each group. | common input rules |

**Result:** An `AnovaResult`, as for `anova_one_way`.

**Errors:** `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative. All values equal gives a no-value error. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.AnovaOneWayFromSummary([]int{5, 5, 5}, []float64{5.34, 7.68, 8.56}, []float64{1.0, 1.1, 1.5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("F = %.4f\np = %.5f\n", r.F, r.PValue)
```

```text
F = 9.3152
p = 0.00362
```

**Method:** Combine the weighted averages for the grand mean, then sum the between and within squares from the summaries.

### `KruskalWallis`

**In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

**Call:** `func KruskalWallis[T Float](groups [][]T, scratch []T, order []int) (KruskalWallisResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | see the call | U or none | a slice of k slices; unit U; k at least 2, each group at least one finite value. | common input rules |
| `scratch` | see the call | U or none | writable work space, at least 2 N elements of U, where N is the total count. | common input rules |
| `order` | see the call | U or none | writable index storage, at least N elements. | common input rules |

**Result:** A `KruskalWallisResult`: unit-free `h`, `df` = k - 1, `p_value` in [0, 1] and `tie_correction` (1 without ties). Inputs stay unchanged.

**Errors:** A group count below 2, an empty group, or a value that is not finite gives an input error named `groups`; a short `scratch` or `order` gives an input error with that name. All values equal gives a no-value error. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
g := [][]float64{{6.9, 5.4, 5.8, 4.6, 4.0}, {8.3, 6.8, 7.8, 9.2, 6.5}, {8.0, 10.5, 8.1, 6.9, 9.3}}
r, err := stats.KruskalWallis(g, make([]float64, 30), make([]int, 15))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("H = %.4f\np = %.4f\n", r.H, r.PValue)
```

```text
H = 8.3900
p = 0.0151
```

**Method:** Rank all values with mid-ranks, compare each group's mean rank with (N + 1) / 2, divide by the rank spread, and take the upper chi-square tail.

### `FTestVariances`

**In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

**Call:** `func FTestVariances[T Float](x, y []T) (FTestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | see the call | U or none | type `&[T]`; unit U; at least 2 finite values. | common input rules |
| `y` | see the call | U or none | type `&[T]`; unit U; at least 2 finite values, not all equal. | common input rules |

**Result:** `FTestResult` with `statistic` F = s1^2/s2^2 (no unit), `df1`, `df2`, `p_less` (lower tail), `p_greater` (upper tail) and `p_two_sided = min(1, 2 min(p_less, p_greater))`. The test is a definition, not read from a source.

**Errors:** a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.FTestVariances([]float64{1, 2, 4, 8}, []float64{1, 2, 3, 4})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("F = %.4f\np = %.4f\n", r.Statistic, r.PTwoSided)
```

```text
F = 5.7500
p = 0.1848
```

**Method:** Divide the two sample variances and read both tails of the F distribution with `n1 - 1` and `n2 - 1` degrees of freedom.

### `Levene`

**In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

**Call:** `func Levene[T Float](groups [][]T, centre Centre[T], work []T) (LeveneResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | see the call | U or none | type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values. | common input rules |
| `centre` | see the call | U or none | type `Centre<T>`; `Mean`, `Median` or `Trimmed(fraction)` with fraction in [0, 1/2). | common input rules |
| `work` | see the call | U or none | type `&mut [T]`; at least N elements, N the total number of values. | common input rules |

**Result:** `LeveneResult` with `statistic` W, `df1 = k - 1`, `df2 = N - k` and `p`, the upper tail of F. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.10.

**Errors:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.Levene([][]float64{{6.9, 5.4, 5.8, 4.6, 4.0}, {8.3, 6.8, 7.8, 9.2, 6.5}, {8.0, 10.5, 8.1, 6.9, 9.3}}, stats.Centre[float64]{Kind: stats.CentreMean}, make([]float64, 15))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("W = %.4f\np = %.4f\n", r.Statistic, r.P)
```

```text
W = 0.2288
p = 0.7989
```

**Method:** Replace each value by its distance from the centre of its group, then run a one-way analysis of variance on these distances and read the upper tail of F.

### `BrownForsythe`

**In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

**Call:** `func BrownForsythe[T Float](groups [][]T, work []T) (LeveneResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | see the call | U or none | type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values. | common input rules |
| `work` | see the call | U or none | type `&mut [T]`; at least N elements, N the total number of values. | common input rules |

**Result:** The same `LeveneResult` as `levene` with the median centre. No unit.

**Errors:** the inputs of `levene` are invalid. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.BrownForsythe([][]float64{{6.9, 5.4, 5.8, 4.6, 4.0}, {8.3, 6.8, 7.8, 9.2, 6.5}, {8.0, 10.5, 8.1, 6.9, 9.3}}, make([]float64, 15))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("W = %.4f\np = %.4f\n", r.Statistic, r.P)
```

```text
W = 0.0664
p = 0.9361
```

**Method:** Run `levene` with the median as the centre.

### `Bartlett`

**In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

**Call:** `func Bartlett[T Float](groups [][]T) (BartlettResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `groups` | see the call | U or none | type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values, none constant. | common input rules |

**Result:** `BartlettResult` with `statistic` T, `df = k - 1` and `p`, the upper tail of chi-square. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.7.

**Errors:** there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.Bartlett([][]float64{{6.9, 5.4, 5.8, 4.6, 4.0}, {8.3, 6.8, 7.8, 9.2, 6.5}, {8.0, 10.5, 8.1, 6.9, 9.3}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("T = %.4f\np = %.4f\n", r.Statistic, r.P)
```

```text
T = 0.2337
p = 0.8897
```

**Method:** Compare the pooled log variance with the log variances of the groups, divide by the correction term, and read the upper tail of chi-square with `k - 1` degrees of freedom.

### `BartlettFromSummary`

**In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

**Call:** `func BartlettFromSummary[T Float](n []int, variance []T) (BartlettResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | see the call | U or none | type `&[usize]`; the size of each group, at least 2. | common input rules |
| `variance` | see the call | U or none | type `&[T]`; unit U squared; the sample variance of each group (divisor n - 1), finite and above 0. | common input rules |

**Result:** The same `BartlettResult` as `bartlett`. No unit.

**Errors:** there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0. An input error satisfies `errors.Is(err, stats.ErrInvalidInput)` and a missing value satisfies `errors.Is(err, stats.ErrNoValue)`.

**Example:**

```go
r, err := stats.BartlettFromSummary([]int{5, 5, 5}, []float64{1.0, 1.21, 2.25})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("T = %.4f\np = %.4f\n", r.Statistic, r.P)
```

```text
T = 0.6770
p = 0.7128
```

**Method:** The same as `bartlett`, from the sizes and variances.

### `MannWhitney`

**In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

**Call:** `func MannWhitney[T Float](x, y []T, alternative Alternative, method Method, continuity bool, scratch []T) (TestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | nonempty finite independent samples in the same unit U, under the common count limit | common input rules |
| `y` | `[]T` | U | nonempty finite independent samples in the same unit U, under the common count limit | common input rules |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |
| `method` | `Method` or `TieMethod` | none | the unit-free choice `Exact` or `Asymptotic` | common input rules |
| `continuity` | `bool` | none | a unit-free boolean, `true` or `false`, for the half-step correction | common input rules |
| `scratch` | `[]T` | none | writable work space for pooled values in U and unit-free counts | at least m + n elements, where m and n are the two sample lengths; Exact also needs floor(m * n / 2) + 1 elements |

**Result:** A `TestResult[T]`, then the error. Fields: `Statistic` (`T`; the test statistic, no unit) and `PValue` (`T`; a probability from 0 to 1, no unit). A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.MannWhitney([]float64{1.5, 2.5, 3.5, 6.5}, []float64{4.5, 5.5, 7.5, 8.5, 9.5}, stats.AlternativeTwoSided, stats.MethodExact, false, make([]float64, 11))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g %.6g\n", result.Statistic, result.PValue)
```

```text
2 0.0634921
```


**Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### `Wilcoxon`

**In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

**Call:** `func Wilcoxon[T Float](data []T, zero ZeroMethod, alternative Alternative, method Method, continuity bool, scratch []T) (TestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `data` | `[]T` | U | finite paired differences in U, at least one, under the common count limit | common input rules |
| `zero` | `ZeroMethod` | none | unit-free `Wilcox` drops zero differences, `Pratt` ranks then omits zeros, and `Zsplit` shares zero ranks equally between signs | common input rules |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |
| `method` | `Method` or `TieMethod` | none | the unit-free choice `Exact` or `Asymptotic` | common input rules |
| `continuity` | `bool` | none | a unit-free boolean, `true` or `false`, for the half-step correction | common input rules |
| `scratch` | `[]T` | none | writable work space for magnitudes in U and unit-free counts | at least n elements; Exact also needs floor(r * (r + 1) / 4) + 1, where r excludes zeros for Wilcox only |

**Result:** A `TestResult[T]`, then the error. Fields: `Statistic` (`T`; the test statistic, no unit) and `PValue` (`T`; a probability from 0 to 1, no unit). A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Wilcoxon([]float64{1.5, -0.5, 2.5, 3.5, -1.5, 4.5}, stats.ZeroMethodWilcox, stats.AlternativeTwoSided, stats.MethodExact, false, make([]float64, 12))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g %.6g\n", result.Statistic, result.PValue)
```

```text
error: invalid input method: exact requires distinct nonzero ranks and an exact count
```


**Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### `FisherExact`

**In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

**Call:** `func FisherExact[T Float](table [2][2]uint64, alternative Alternative) (TestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`. Give the type argument, for example `stats.FisherExact[float64](...)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | `[2][2]uint64` | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |

**Result:** A `TestResult[T]`, then the error. Fields: `Statistic` (`T`; the test statistic, no unit) and `PValue` (`T`; a probability from 0 to 1, no unit). A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero.

**Errors:** The table total overflows or exceeds its permitted range. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.FisherExact[float64]([2][2]uint64{{1, 9}, {11, 3}}, stats.AlternativeTwoSided)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g %.6g\n", result.Statistic, result.PValue)
```

```text
0.030303 0.00275946
```


**Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### `FisherConditionalOddsRatio`

**In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

**Call:** `func FisherConditionalOddsRatio[T Float](table [2][2]uint64) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`. Give the type argument, for example `stats.FisherConditionalOddsRatio[float64](...)`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | `[2][2]uint64` | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

**Errors:** The table total overflows or exceeds its permitted range. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.FisherConditionalOddsRatio[float64]([2][2]uint64{{1, 9}, {11, 3}})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
0.0372091
```


**Method:** Search log odds until the conditional expected count equals the observed count.

### `FisherOddsRatioInterval`

**In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

**Call:** `func FisherOddsRatioInterval[T Float](table [2][2]uint64, confidence T, alternative Alternative) (T, T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | `[2][2]uint64` | none | [[a, b], [c, d]], four nonnegative u64 counts | total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow |
| `confidence` | `T` | none | unit-free confidence level | finite and strictly between 0 and 1 |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |

**Result:** Two values of type `T` (no unit), the lower and the upper bound, then the error. Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity).

**Errors:** The table total overflows or exceeds its permitted range. Confidence is invalid. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
lower, upper, err := stats.FisherOddsRatioInterval([2][2]uint64{{1, 9}, {11, 3}}, 0.95, stats.AlternativeTwoSided)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g %.6g\n", lower, upper)
```

```text
0.000636003 0.425866
```


**Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### `Pearson`

**In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

**Call:** `func Pearson[T Float](x, y []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Pearson([]float64{1, 2, 3, 4, 5}, []float64{2, 4, 5, 4, 5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
0.774597
```


**Method:** Use corrected sums of distances from the two means.

### `PearsonTest`

**In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

**Call:** `func PearsonTest[T Float](x, y []T, alternative Alternative) (TestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `y` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |

**Result:** A `TestResult[T]`, then the error. Fields: `Statistic` (`T`; the test statistic, no unit) and `PValue` (`T`; a probability from 0 to 1, no unit). A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.PearsonTest([]float64{1, 2, 3, 4, 5}, []float64{2, 4, 5, 4, 5}, stats.AlternativeTwoSided)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g %.6g\n", result.Statistic, result.PValue)
```

```text
0.774597 0.124027
```


**Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### `Spearman`

**In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

**Call:** `func Spearman[T Float](x, y []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `scratch` | `[]T` | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.Spearman([]float64{1, 2, 3, 4, 5}, []float64{2, 4, 5, 4, 5}, make([]float64, 15))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
0.737865
```


**Method:** Compute Pearson correlation of tie-averaged ranks.

### `SpearmanTest`

**In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

**Call:** `func SpearmanTest[T Float](x, y []T, alternative Alternative, scratch []T) (TestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `y` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least three values each, under the common count limit |
| `alternative` | `Alternative` | none | a unit-free choice, `TwoSided`, `Less` or `Greater` | common input rules |
| `scratch` | `[]T` | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

**Result:** A `TestResult[T]`, then the error. Fields: `Statistic` (`T`; the test statistic, no unit) and `PValue` (`T`; a probability from 0 to 1, no unit). A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.SpearmanTest([]float64{1, 2, 3, 4, 5}, []float64{2, 4, 5, 4, 5}, stats.AlternativeTwoSided, make([]float64, 15))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g %.6g\n", result.Statistic, result.PValue)
```

```text
0.737865 0.154619
```


**Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

### `KendallTauB`

**In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

**Call:** `func KendallTauB[T Float](x, y []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.KendallTauB([]float64{1, 2, 3, 4, 5}, []float64{2, 4, 5, 4, 5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
0.67082
```


**Method:** Compare every pair and adjust agreement counts for ties.

### `KendallTauBMerge`

**In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

**Call:** `func KendallTauBMerge[T Float](x, y []T, scratch []T) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `y` | `[]T` | U | paired finite values, each in its own unit | equal lengths, at least two values each, under the common count limit |
| `scratch` | `[]T` | none | writable work space, at least 3 * n elements | it holds copies in the input units and unit-free ranks or counts |

**Result:** A `T`, the type of the input (`float32` or `float64`), then the error. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

**Errors:** An input breaks a rule in [Common input rules](#common-input-rules). Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the common count limit. Scratch is too short or its size overflows. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
result, err := stats.KendallTauBMerge([]float64{1, 2, 3, 4, 5}, []float64{2, 4, 5, 4, 5}, make([]float64, 15))
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6g\n", result)
```

```text
0.67082
```


**Method:** Sort paired values and count reversed pairs with merge sorting.

### `ChiSquareIndependence`

**In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

**Call:** `func ChiSquareIndependence[T Float](table []uint64, rows, cols int, yates bool) (CategoricalTest[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | see call | none | counts, row by row, `rows * cols` values of type u64; each row and each column sum above 0; total below 2^24 for f32 or 2^53 for f64. | common input rules |
| `rows` | see call | none | unit-free sizes, each at least 2. | common input rules |
| `cols` | see call | none | unit-free sizes, each at least 2. | common input rules |
| `yates` | see call | none | true applies the continuity correction; allowed for 2 x 2 only. | common input rules |

**Result:** CategoricalTest[T]: Statistic, DF, PValue, MinExpected (all T). A `CategoricalTest` with the unit-free statistic, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count. An independent table gives 0 and 1.

**Errors:** The table has the wrong length, a zero row or column sum, a zero total or a count the type cannot hold; rows or cols is below 2; yates is set for a table that is not 2 x 2. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.ChiSquareIndependence[float64]([]uint64{10, 20, 30, 40}, 2, 2, false)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g %g %.6g %g\n", r.Statistic, r.DF, r.PValue, r.MinExpected)
```

```text
0.793651 1 0.372998 12
```

**Method:** Form each expected count from the integer margins and each difference from exact integers, sum the terms, and take the upper tail of the chi-square distribution with the incomplete gamma function.

### `ExpectedCounts`

**In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

**Call:** `func ExpectedCounts[T Float](table []uint64, rows, cols int) ([]T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | see call | none | counts, row by row, `rows * cols` values of type u64; no zero row or column sum. | common input rules |
| `rows` | see call | none | unit-free sizes, each at least 1. | common input rules |
| `cols` | see call | none | unit-free sizes, each at least 1. | common input rules |
| `out` | see call | none | output slice of at least `rows * cols` values of type T. | common input rules |

**Result:** a new slice of rows*cols values of T, row by row. Nothing; the first `rows * cols` values of `out` hold the expected counts, row by row.

**Errors:** The table has the wrong length, a zero row or column sum or a zero total; out is shorter than rows * cols. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.ExpectedCounts[float64]([]uint64{10, 20, 30, 40}, 2, 2)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Println(r)
```

```text
[12 18 28 42]
```

**Method:** Divide the product of the integer margins by the total in the type T.

### `ChiSquareGof`

**In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

**Call:** `func ChiSquareGof[T Float](observed []uint64, expected []T, estimatedParameters int) (CategoricalTest[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `observed` | see call | none | counts per class, u64 values; total below 2^24 for f32 or 2^53 for f64. | common input rules |
| `expected` | see call | none | expected counts, finite values above 0, the length of `observed`, with the same sum within 1e-8 relative. | common input rules |
| `estimated_parameters` | see call | none | unit-free count of parameters estimated from the data. | common input rules |

**Result:** CategoricalTest[T]. A `CategoricalTest` with the statistic, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**Errors:** An expected value is not above 0 or not finite; the lengths differ; the sums differ by more than 1e-8 relative; the degrees of freedom are below 1. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.ChiSquareGof([]uint64{6, 4}, []float64{5, 5}, 0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g %g %.6g %g\n", r.Statistic, r.DF, r.PValue, r.MinExpected)
```

```text
0.4 1 0.527089 5
```

**Method:** Sum the terms with compensation and take the upper tail of the chi-square distribution.

### `ChiSquareGofUniform`

**In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

**Call:** `func ChiSquareGofUniform[T Float](observed []uint64) (CategoricalTest[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `observed` | see call | none | counts per class, at least 2 u64 values with a total above 0; total below 2^24 for f32 or 2^53 for f64. | common input rules |

**Result:** CategoricalTest[T]. A `CategoricalTest` with the statistic, k - 1 degrees of freedom, the upper-tail p-value in [0, 1] and the expected count N / k.

**Errors:** There are fewer than 2 classes, the total is 0, or the total overflows or is too large for the type. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.ChiSquareGofUniform[float64]([]uint64{6, 4})
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g %g %.6g %g\n", r.Statistic, r.DF, r.PValue, r.MinExpected)
```

```text
0.4 1 0.527089 5
```

**Method:** Set E = N / k for every class, sum (O - E)^2 / E and take the chi-square tail.

### `GTestGof`

**In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `func GTestGof[T Float](observed []uint64, expected []T, estimatedParameters int) (CategoricalTest[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `observed` | see call | none | counts per class, u64 values. | common input rules |
| `expected` | see call | none | expected counts, finite values above 0, with the same sum as `observed` within 1e-8 relative. | common input rules |
| `estimated_parameters` | see call | none | unit-free count of parameters estimated from the data. | common input rules |

**Result:** CategoricalTest[T]. A `CategoricalTest` with G, the degrees of freedom k - 1 - estimated_parameters, the upper-tail p-value in [0, 1] and the smallest expected count.

**Errors:** The same inputs as `chi_square_gof` are rejected. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.GTestGof([]uint64{6, 4}, []float64{5, 5}, 0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g %g %.6g %g\n", r.Statistic, r.DF, r.PValue, r.MinExpected)
```

```text
0.40271 1 0.525693 5
```

**Method:** Sum each term as O (ln(1 + x) - x) + (O - E)^2 / E with x = (O - E) / E, which is equal and does not cancel, add back the sum of O - E, and take the chi-square tail.

### `GTestIndependence`

**In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

**Call:** `func GTestIndependence[T Float](table []uint64, rows, cols int) (CategoricalTest[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | see call | none | counts, row by row, `rows * cols` values of type u64; no zero row or column sum; total below 2^24 for f32 or 2^53 for f64. | common input rules |
| `rows` | see call | none | unit-free sizes, each at least 2. | common input rules |
| `cols` | see call | none | unit-free sizes, each at least 2. | common input rules |

**Result:** CategoricalTest[T]. A `CategoricalTest` with G, the degrees of freedom (rows - 1)(cols - 1), the upper-tail p-value in [0, 1] and the smallest expected count.

**Errors:** The table is rejected for the reasons of `chi_square_independence`. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.GTestIndependence[float64]([]uint64{10, 20, 30, 40}, 2, 2)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g %g %.6g %g\n", r.Statistic, r.DF, r.PValue, r.MinExpected)
```

```text
0.804349 1 0.369796 12
```

**Method:** Sum each cell as O ln(O / E) - (O - E), which has the same total because the sums of O and E are equal, double it and take the chi-square tail.

### `CramersV`

**In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

**Call:** `func CramersV[T Float](table []uint64, rows, cols int) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `table` | see call | none | counts, row by row, `rows * cols` values of type u64; no zero row or column sum. | common input rules |
| `rows` | see call | none | unit-free sizes, each at least 2. | common input rules |
| `cols` | see call | none | unit-free sizes, each at least 2. | common input rules |

**Result:** a `T` from 0 to 1, no unit. A unit-free value in [0, 1].

**Errors:** The table is rejected for the reasons of `chi_square_independence`. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.CramersV[float64]([]uint64{10, 0, 0, 10}, 2, 2)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g\n", r)
```

```text
1
```

**Method:** Divide the chi-square statistic by N times min(rows - 1, cols - 1) and take the square root.

### `PhiCoefficient`

**In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

**Call:** `func PhiCoefficient[T Float](a, b, c, d uint64) (T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | see call | none | the four cells of [[a, b], [c, d]], u64 counts; no margin is 0. | common input rules |
| `b` | see call | none | the four cells of [[a, b], [c, d]], u64 counts; no margin is 0. | common input rules |
| `c` | see call | none | the four cells of [[a, b], [c, d]], u64 counts; no margin is 0. | common input rules |
| `d` | see call | none | the four cells of [[a, b], [c, d]], u64 counts; no margin is 0. | common input rules |

**Result:** a `T` from -1 to 1, no unit. A unit-free value in [-1, 1].

**Errors:** A margin of the table is 0 (no value), or a product of counts is too large. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.PhiCoefficient[float64](5, 0, 0, 5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g\n", r)
```

```text
1
```

**Method:** Form a d - b c from exact integers and divide by the root of the product of the margins.

### `McNemar`

**In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

**Call:** `func McNemar[T Float](b, c uint64, exact bool) (TestResult[T], error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `b` | see call | none | the two discordant counts, u64; b + c above 0 and below 2^24 for f32 or 2^53 for f64. | common input rules |
| `c` | see call | none | the two discordant counts, u64; b + c above 0 and below 2^24 for f32 or 2^53 for f64. | common input rules |
| `exact` | see call | none | true for the exact binomial p-value, false for the chi-square form. | common input rules |

**Result:** a `TestResult[T]`: `Statistic` and `PValue`. A TestResult with the unit-free statistic ((b - c)^2 / (b + c), or min(b, c) when exact) and the p-value in [0, 1].

**Errors:** b + c is 0, or it overflows or is too large for the type. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.McNemar[float64](0, 3, true)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g %.6g\n", r.Statistic, r.PValue)
```

```text
0 0.25
```

**Method:** Exact: p = min(1, 2 P(X <= min(b, c))) with X binomial(b + c, 1/2); beyond 1000 use the regularised incomplete beta function.

### `PAdjust`

**In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

**Call:** `func PAdjust[T Float](p []T, method AdjustMethod) ([]T, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | see call | none | unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices. | common input rules |
| `alpha` | see call | none | unit-free level, above 0 and below 1. | common input rules |
| `reject` | see call | none | unit-free level, above 0 and below 1. | common input rules |
| `out` | see call | none | writable slices of at least `p.len()` elements each; the crate does not allocate. | common input rules |
| `out_flags` | see call | none | writable slices of at least `p.len()` elements each; the crate does not allocate. | common input rules |
| `work` | see call | none | writable slices of at least `p.len()` elements each; the crate does not allocate. | common input rules |

**Result:** a new `[]T` of adjusted p-values in the input order, each in [0, 1]. `p_adjust` writes the adjusted p-values, in the input order, each in [0, 1]. `reject` writes the flags and returns the number of rejections.

**Errors:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
r, err := stats.PAdjust([]float64{0.01, 0.04, 0.03, 0.005}, stats.AdjustHolm)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Printf("%.6g\n", r)
```

```text
[0.03 0.06 0.06 0.02]
```

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

### `Reject`

**In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

**Call:** `func Reject[T Float](p []T, alpha T, method AdjustMethod) ([]bool, int, error)`. For single precision, pass `float32` values: the result is then a `float32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | see call | none | unit-free p-values, each finite and in [0, 1], at least one; `method`: one of the seven unit-free `AdjustMethod` choices. | common input rules |
| `alpha` | see call | none | unit-free level, above 0 and below 1. | common input rules |
| `reject` | see call | none | unit-free level, above 0 and below 1. | common input rules |
| `out` | see call | none | writable slices of at least `p.len()` elements each; the crate does not allocate. | common input rules |
| `out_flags` | see call | none | writable slices of at least `p.len()` elements each; the crate does not allocate. | common input rules |
| `work` | see call | none | writable slices of at least `p.len()` elements each; the crate does not allocate. | common input rules |

**Result:** a `[]bool` with true for a rejected test, in the input order, and the number of rejections. `reject` writes one flag per p-value, in the input order: 1 for a rejected test, 0 otherwise; it returns the number of rejections.

**Errors:** `p` is empty, or holds a NaN, an infinite value or a value outside [0, 1]; `alpha` is not in (0, 1); an output or `work` slice is shorter than `p`. The error satisfies `errors.Is(err, stats.ErrInvalidInput)`. When the inputs are valid but no finite result exists, it satisfies `errors.Is(err, stats.ErrNoValue)`. Correct the input that the error text names.

**Example:**

```go
flags, count, err := stats.Reject([]float64{0.01, 0.04, 0.03, 0.005}, 0.05, stats.AdjustBenjaminiHochberg)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
fmt.Println(flags, count)
```

```text
[true true true true] 4
```

**Method:** Bonferroni `min(1, m p_i)`; Sidak `1 - (1 - p_i)^m`; Holm and Holm-Sidak take running maxima over the sorted p-values; Hochberg, Benjamini-Hochberg and Benjamini-Yekutieli take running minima from the largest value. Hochberg needs independent tests or some positive dependence; Benjamini-Yekutieli works under any dependence. There is no `_u` form: the adjusted values are probabilities.

Not in this language: isfinite, isnan, totalcmp, from_number, number, from_f64, to_f64, abs, min, max, floor, mul_add, sqrt, exp, ln, ln_gamma, erfc, kaplan_meier, kaplan_meier_at, kaplan_meier_quantile, kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall

### `DescribeSample`

**In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape.

**Call:** `func DescribeSample[T Float](data []T, confidence T, work []T) (SampleSummary[T], error)`. The same call accepts `float32` slices.

**Inputs:** `data` needs at least two finite values; `confidence` is finite and strictly between 0 and 1. `work` needs at least `len(data)` elements. The function sorts a copy in `work`; use separate storage to preserve `data`.

**Result:** `SampleSummary[T]` holds `Count`, `Mean`, `Variance`, `StdDev`, `StdError`, `MeanLow`, `MeanHigh`, `Smallest`, `Q1`, `Median`, `Q3`, `Largest`, `IQR`, `Skewness` and `Kurtosis`. Variance uses divisor n−1, quartiles use type 7 and the mean interval uses Student t. Shape fields are pointers: nil means too few values or zero spread. Constant data gives a point interval. Location, spread and interval fields use the data unit; variance uses its square and shape has no unit.

**Errors:** Invalid input names `data`, `confidence` or `work`. A nonfinite calculation gives `ErrNoValue`.

**Method:** Calls the existing moments, quantile and t-test routines; effect-size intervals follow `docs/methods/whole_task.md`.

### `CompareTwoGroups`

**In plain words:** Compare the means of two groups with the Welch test, with the effect sizes of Cohen and Hedges.

**Call:** `func CompareTwoGroups[T Float](x, y []T, confidence T) (GroupComparison[T], error)`. The same call accepts `float32` slices.

**Inputs:** Each sample needs at least two finite values. `confidence` is finite and strictly between 0 and 1.

**Result:** `GroupComparison[T]` holds `CountX`, `CountY`, `MeanX`, `MeanY`, `Difference` (x minus y), `T`, `DF`, `PTwoSided`, `DifferenceLow`, `DifferenceHigh`, `CohenD`, `HedgesG`, `GLow` and `GHigh`. The difference interval uses Welch t. The interval of g uses a normal approximation, which is less accurate below 20 values per group. Means, difference and its interval use the data unit; other real fields have no unit.

**Errors:** Invalid input names `x`, `y` or `confidence`. Both groups constant, or a nonfinite calculation, gives `ErrNoValue`.

**Method:** Calls the existing moments, quantile and t-test routines; effect-size intervals follow `docs/methods/whole_task.md`.

### `ComparePaired`

**In plain words:** Compare before and after values of the same items in one record.

**Call:** `func ComparePaired[T Float](before, after []T, confidence T) (PairedComparison[T], error)`. The same call accepts `float32` slices.

**Inputs:** Both slices need at least two finite values and equal lengths. `confidence` is finite and strictly between 0 and 1.

**Result:** `PairedComparison[T]` holds `Count`, `MeanDifference` (after minus before), `SDDifference`, `T`, `DF`, `PTwoSided`, `DifferenceLow`, `DifferenceHigh`, `EffectDz`, `DzLow` and `DzHigh`. The difference interval uses a paired t test. The dz interval uses a normal approximation, which is less accurate below 20 pairs. Differences, their spread and interval use the data unit; other real fields have no unit.

**Errors:** Invalid input names `before`, `after` or `confidence`. Constant differences, or a nonfinite calculation, gives `ErrNoValue`.

**Method:** Calls the existing moments, quantile and t-test routines; effect-size intervals follow `docs/methods/whole_task.md`.

### Streaming names

The C streaming operations use Go constructors and methods. All accept `float32` and `float64` through the type parameter `T`. The matching names are:

| C header function | Go name |
|---|---|
| `exponential_moments_count` | `ExponentialMoments.Count` |
| `exponential_moments_init` | `NewExponentialMoments` |
| `exponential_moments_mean` | `ExponentialMoments.Mean` |
| `exponential_moments_push` | `ExponentialMoments.Push` |
| `exponential_moments_push_array` | `ExponentialMoments.PushSlice` |
| `exponential_moments_standard_deviation` | `ExponentialMoments.StandardDeviation` |
| `exponential_moments_variance` | `ExponentialMoments.Variance` |
| `running_covariance_correlation` | `RunningCovariance.Correlation` |
| `running_covariance_count` | `RunningCovariance.Count` |
| `running_covariance_covariance` | `RunningCovariance.Covariance` |
| `running_covariance_init` | `NewRunningCovariance` |
| `running_covariance_intercept` | `RunningCovariance.Intercept` |
| `running_covariance_merge` | `RunningCovariance.Merge` |
| `running_covariance_push` | `RunningCovariance.Push` |
| `running_covariance_push_array` | `RunningCovariance.PushSlice` |
| `running_covariance_slope` | `RunningCovariance.Slope` |
| `running_histogram_init` | `NewRunningHistogram` |
| `running_histogram_merge` | `RunningHistogram.Merge` |
| `running_histogram_push_array` | `RunningHistogram.PushSlice` |
| `running_histogram_push_array_skipping` | `RunningHistogram.PushSliceSkipping` |
| `running_histogram_quantile_bins` | `RunningHistogram.QuantileBins` |
| `running_moments_count` | `RunningMoments.Count` |
| `running_moments_init` | `NewRunningMoments` |
| `running_moments_kurtosis` | `RunningMoments.Kurtosis` |
| `running_moments_max` | `RunningMoments.Max` |
| `running_moments_mean` | `RunningMoments.Mean` |
| `running_moments_merge` | `RunningMoments.Merge` |
| `running_moments_min` | `RunningMoments.Min` |
| `running_moments_push` | `RunningMoments.Push` |
| `running_moments_push_array` | `RunningMoments.PushSlice` |
| `running_moments_skewness` | `RunningMoments.Skewness` |
| `running_moments_standard_deviation` | `RunningMoments.StandardDeviation` |
| `running_moments_standard_error` | `RunningMoments.StandardError` |
| `running_moments_variance` | `RunningMoments.Variance` |
| `running_moments_variance_population` | `RunningMoments.VariancePopulation` |
| `running_sketch_init` | `NewQuantileSketch` |
| `running_sketch_merge` | `QuantileSketch.Merge` |
| `running_sketch_push_array` | `QuantileSketch.PushSlice` |
| `running_sketch_push_array_skipping` | `QuantileSketch.PushSliceSkipping` |
| `running_sketch_quantile` | `QuantileSketch.Quantile` |
| `running_weighted_count` | `RunningWeighted.Count` |
| `running_weighted_init` | `NewRunningWeighted` |
| `running_weighted_mean` | `RunningWeighted.Mean` |
| `running_weighted_merge` | `RunningWeighted.Merge` |
| `running_weighted_push` | `RunningWeighted.Push` |
| `running_weighted_push_array` | `RunningWeighted.PushSlice` |
| `running_weighted_sum_of_weights` | `RunningWeighted.SumOfWeights` |
| `running_weighted_variance` | `RunningWeighted.Variance` |

`NewRunningMoments[T]()` and `NewRunningCovariance[T]()` return empty states. Their `Count()` methods return exact `uint64` counts. Covariance methods return sample covariance, Pearson correlation, slope and intercept of y on x. Each takes no argument and returns `(T, error)`; covariance uses the product of the data units, slope uses y units per x unit, intercept uses y units, and correlation has no unit. `Push(x, y)` adds one finite pair, `PushSlice(xs, ys)` adds equal-length slices, and `Merge(other)` joins two states. Too few pairs gives invalid input; zero spread for correlation or slope gives `ErrNoValue`.

`NewExponentialMoments(alpha)` returns `(*ExponentialMoments[T], error)` and needs finite `0 < alpha <= 1`. `Push(x)` and `PushSlice(xs)` add finite values in order. `Count()` returns `uint64`; `Mean()`, `Variance()` and `StandardDeviation()` return `(T, error)`. An empty state gives invalid input. Mean and standard deviation use the data unit and variance uses its square. Nonfinite results give `ErrNoValue`.

The covariance and exponential `PushSlice` methods stop at the first error and retain earlier valid additions. Unequal covariance slice lengths fail before a change. Empty slices succeed. Counts must stay below the exact count limit of the number type.

`NewRunningHistogram(edges)` returns `(*RunningHistogram[T], error)` for finite, strictly increasing edges. `PushSlice(xs)` counts finite values; invalid input leaves the state unchanged. `PushSliceSkipping(xs)` returns `(int, error)`, skipping nonfinite values and reporting their count. `Merge(other)` needs identical edges and checks count overflow. `QuantileBins(q)` returns `(lo, hi T, err error)` for finite `0 <= q <= 1`; a quantile outside the edges gives `ErrNoValue`. Bounds use the data unit and counts have no unit. Bins include their left edge, and the last bin also includes its right edge.


`RunningMoments` methods `Mean()`, `Min()` and `Max()` return `(T, error)` and need at least one value. `Variance()` returns sample variance and needs two values; `VariancePopulation()` divides by the count and needs one. `StandardDeviation()` is the square root of sample variance; `StandardError()` is the square root of sample variance divided by count. `Skewness(bias)` and `Kurtosis(bias)` return dimensionless shape measures, with excess kurtosis; pass `BiasBiased` or `BiasCorrected`. Corrected skewness needs three values and corrected kurtosis needs four; zero spread gives `ErrNoValue`. `Push(x)` adds one finite value; `PushSlice(xs)` checks the entire slice before adding values, and invalid input leaves the state unchanged. `Merge(other)` joins another state.

`NewRunningWeighted[T]()` makes an empty weighted state. `Push(x, w)` adds a finite value and a finite weight strictly above zero. `PushSlice(xs, ws)` needs equal lengths and adds pairs in order; on a failing pair, earlier valid pairs remain. Unequal lengths fail before a change, and empty slices succeed. `Merge(other)` joins two states. `Count()` gives the `uint64` count, `SumOfWeights()` gives `T`, and `Mean()` and `Variance()` return `(T, error)`. Variance divides the weighted squared deviations by the sum of weights. Empty mean and variance give invalid input; weight sums that the type cannot hold give `ErrNoValue`. Mean uses the data unit and variance its square.

`NewQuantileSketch(relativeError, minAbs, bins)` returns `(*QuantileSketch[T], error)` with Go-owned count buffers. It needs finite `0 < relativeError < 1`, positive finite `minAbs`, at least one bin per sign and a finite covered range. `PushSlice(xs)` checks for nonfinite values before adding any; `PushSliceSkipping(xs)` skips nonfinite values and returns their count as `(int, error)`. `Merge(other)` requires matching parameters and bin counts. `Quantile(q)` needs a nonempty state and `q` in `[0, 1]`, and returns `(SketchQuantile[T], error)`. The record has `Value` in the data unit and `BoundHolds`, which states whether the relative error bound holds for that result. Values outside the covered range are counted, and a quantile in that range does not claim the bound.

## Errors

Every function can return an error. There are two sentinel values and two error types.

- `ErrInvalidInput`: an argument breaks a rule. The text is `invalid input {name}: {reason}`.
- `ErrNoValue`: the inputs are valid, but no finite result exists. The text is `no value: {reason}`.
- `*InvalidInputError` has the string fields `Name` and `Reason`. `*NoValueError` has the string field `Reason`.

Use `errors.Is(err, stats.ErrInvalidInput)` to classify an error. Use `errors.As(err, &bad)` with `var bad *stats.InvalidInputError` or `*stats.NoValueError` to read its fields. The Quick start shows both calls.

## Number types

- `Float` is the type set `~float32 | ~float64`. Every function has the type parameter `T Float`. Go infers `T` from the slices. Give it by hand when no argument has type `T`, as for `FisherExact[float64]`.
- `TestResult[T]` holds `Statistic` and `PValue`.
- A table of counts is `[2][2]uint64`.
- `Rank` takes an `[]int` for `order`.
- `QuantileType` is `QuantileTypeType1` to `QuantileTypeType9`. `Bias` is `BiasBiased` or `BiasCorrected`. `Alternative` is `AlternativeTwoSided`, `AlternativeLess` or `AlternativeGreater`. `Method` is `MethodExact` or `MethodAsymptotic`. `TieMethod` is `TieMethodAverage`, `TieMethodMin`, `TieMethodMax`, `TieMethodDense` or `TieMethodOrdinal`. `ZeroMethod` is `ZeroMethodWilcox`, `ZeroMethodPratt` or `ZeroMethodZsplit`.
- `MadNormalConstant`, `SnNormalConstant` and `QnNormalConstant` are the multipliers that make each scale measure match a normal distribution. `Version` is the library version string.

## Accuracy

The tests compared every Go result with a high-precision reference value, within a tolerance of a few steps of the number type, for both `float32` and `float64`. The Go code follows the steps of the Rust code, so a Go result can differ from the Rust result in the last bits. The shared validation report lists the largest error of all functions: 1.12 times the unit of rounding of the number type, scaled for the case. The Rust, C, Perl and Go pages share this report.

### Forms with uncertainty that are not in this language yet

| Name | Reason |
|---|---|
| `trimmed_mean_u` | not in this language yet |
| `winsorized_mean_u` | not in this language yet |

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

- **Go v0.1.2:** The module `ricemath.com/descriptive-stats` v0.1.2 is on the module proxy, so `go get ricemath.com/descriptive-stats@v0.1.2` works. You can also build it from a checkout, as the Install section shows.
- **Unreleased:** This page now has a plain-words section for every function. It lists inputs, units, limits, results and errors, with examples that the tests run.
- **Rust 0.1.1 (2026-12-08):** The Go package has the same 36 functions as this Rust release, with weighted percentiles, corrected weighted variances, the Hodges-Lehmann shift, correlation tests with p-values, a faster Kendall correlation and the conditional odds ratio with its interval.
- **Rust 0.1.0 (2026-12-08):** First release of the functions. Sorting, ranks, quantiles, means, spread measures, group tests, Fisher tests and correlations.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

## Technical notes

- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- Go documentation: https://pkg.go.dev/ricemath.com/descriptive-stats and [docs/go.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/go.md) for how the port is made and checked.
- The Go tests hold every replayed result within the tolerance of its reference row. The tests of this page run every example above and compare the printed result with the text block that follows it.
- The licence files are the same as the files in the repository root.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
