# @ricemath/stats, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/vb/README.md)

This library helps programs describe a set of numbers and compare two sets.
It finds a typical value and shows how far values differ from one another.
It can also check whether two measurements tend to rise together.
Engineers, scientists and other people who work with measured numbers can use it.
For example, a workshop can compare delivery times from two suppliers and find a typical wait.
You give the numbers to a function, which is a named operation in your program.
The function gives a result or tells you why it cannot give one.

The package `@ricemath/stats` brings this library to JavaScript and TypeScript. Every number comes from the
`stats.wasm` file in the package. The file is a WebAssembly module, which is a compact program that runs in
Node and in a browser. The JavaScript code only moves numbers into the module and out of it.

## Install

```sh
npm install @ricemath/stats
```

- Version: the latest release is 0.1.1, from 2026-12-12.
- Runtime: Node 22 or later, or a browser that runs WebAssembly.
- Format: the package is an ES module only. Use `import`, not `require`. It has no dependencies.
- Types: the file `stats.d.ts` gives the TypeScript types.

The import line:

```js
import { load, StatsError } from "@ricemath/stats";
```

## Quick start

### In Node

Save this program as `example.mjs`. Then run `node example.mjs`. Each `// =>` comment shows one output line.

```js
import { load } from "@ricemath/stats";

const m = await load(); // loads the stats.wasm file of this package
const data = [4, 1, 3, 2];

console.log(m.f64.mean(data));
// => 2.5
console.log(m.f64.quantile(data, 0.75, 6)); // code 6 is Hyndman-Fan type 7
// => 3.25
console.log(m.f64.variance(data, 1)); // code 1 is the corrected variance
// => 1.6666666666666667
```

### An error

A bad input makes the call throw a `StatsError`. This program shows the error.

```js
import { load, StatsError } from "@ricemath/stats";

const m = await load();

try {
  m.f64.mean([1, Number.NaN]);
} catch (e) {
  if (!(e instanceof StatsError)) throw e;
  console.log(e.code, e.input, e.reason);
  // => invalid_input data every value must be finite (no NaN, no infinity)
}
```

### In a browser

`load()` with no argument gets `stats.wasm` with `fetch`. It uses the address of `stats.js` to find the file.
Thus keep `stats.wasm` in the same folder as `stats.js`.

```js
import { load } from "@ricemath/stats";

const m = await load();
console.log(m.f64.median([3, 1, 2]));
```

A bundler can move `stats.js` away from `stats.wasm`. Then copy `node_modules/@ricemath/stats/stats.wasm` to
your static files. Get the file yourself and give `load` the bytes or a compiled `WebAssembly.Module`.

```js
import { load } from "@ricemath/stats";

const wasmUrl = "/assets/stats.wasm"; // the address of your copy
const bytes = await (await fetch(wasmUrl)).arrayBuffer();

const fromBytes = await load(bytes);
const fromModule = await load(await WebAssembly.compile(bytes));
```

## Functions

`await load(source)` gives an object `m` with `version`, `exports`, `functionNames`, `f64` and `f32`.
`m.f64` computes in double precision. `m.f32` computes in single precision. The two objects have the same members.
Each section below shows the `f64` call. The `f32` call has the same arguments.
In each example, `m` is the object that `await load()` gives.

The package also exports `STATUS` (the frozen status kinds), `StatsError` (the error class) and the
function `call(name, args)`. The function `call` runs a module function by name, with arguments packed as the module ABI says.

Rules for all functions:

- A data value must be a finite number. NaN and infinity are not allowed, unless a section says so.
- An input slice is a number array, a `Float32Array` or a `Float64Array`. The package copies it and never changes your input.
- A data slice must have fewer than 2^24 values for `f32` or 2^53 values for `f64`.
- One call accepts at most 16777216 argument slots. More is a `bad_call`.
- A 2 by 2 table is `[[a, b], [c, d]]`. Each count is a safe integer or a `bigint`. It is not negative.
- Each section gives its own minimum length. The unit `U` of the data stays the unit of the result, unless the section says otherwise.
- An option is a number code. The codes start at 0. A section names the codes of its options.

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp

| Function | Call | Result type |
|---|---|---|
| [`pearsonTest`](#pearsontest) | `m.f64.pearsonTest(x, y, alternative)` | `TestResult` |
| [`spearmanTest`](#spearmantest) | `m.f64.spearmanTest(x, y, alternative)` | `TestResult` |
| [`pearson`](#pearson) | `m.f64.pearson(x, y)` | `number` |
| [`spearman`](#spearman) | `m.f64.spearman(x, y)` | `number` |
| [`kendallTauB`](#kendalltaub) | `m.f64.kendallTauB(x, y)` | `number` |
| [`kendallTauBMerge`](#kendalltaubmerge) | `m.f64.kendallTauBMerge(x, y)` | `number` |
| [`fisherExact`](#fisherexact) | `m.f64.fisherExact(table, alternative)` | `TestResult` |
| [`fisherConditionalOddsRatio`](#fisherconditionaloddsratio) | `m.f64.fisherConditionalOddsRatio(table)` | `number` |
| [`fisherOddsRatioInterval`](#fisheroddsratiointerval) | `m.f64.fisherOddsRatioInterval(table, confidence, alternative)` | `Interval` |
| [`mannWhitney`](#mannwhitney) | `m.f64.mannWhitney(x, y, alternative, method, continuity)` | `TestResult` |
| [`mean`](#mean) | `m.f64.mean(data)` | `number` |
| [`variance`](#variance) | `m.f64.variance(data, bias)` | `number` |
| [`skewness`](#skewness) | `m.f64.skewness(data, bias)` | `number` |
| [`kurtosis`](#kurtosis) | `m.f64.kurtosis(data, bias)` | `number` |
| [`weightedMean`](#weightedmean) | `m.f64.weightedMean(data, weights)` | `number` |
| [`weightedVariance`](#weightedvariance) | `m.f64.weightedVariance(data, weights)` | `number` |
| [`weightedVarianceFrequency`](#weightedvariancefrequency) | `m.f64.weightedVarianceFrequency(data, weights)` | `number` |
| [`weightedVarianceReliability`](#weightedvariancereliability) | `m.f64.weightedVarianceReliability(data, weights)` | `number` |
| [`sortValues`](#sortvalues) | `m.f64.sortValues(data)` | `number[]` |
| [`median`](#median) | `m.f64.median(data)` | `number` |
| [`rank`](#rank) | `m.f64.rank(data, method)` | `number[]` |
| [`trimmedMean`](#trimmedmean) | `m.f64.trimmedMean(data, proportion)` | `number` |
| [`winsorizedMean`](#winsorizedmean) | `m.f64.winsorizedMean(data, proportion)` | `number` |
| [`hodgesLehmann`](#hodgeslehmann) | `m.f64.hodgesLehmann(data)` | `number` |
| [`hodgesLehmannShift`](#hodgeslehmannshift) | `m.f64.hodgesLehmannShift(x, y)` | `number` |
| [`quantile`](#quantile) | `m.f64.quantile(data, p, kind)` | `number` |
| [`quantileSorted`](#quantilesorted) | `m.f64.quantileSorted(sorted, p, kind)` | `number` |
| [`iqr`](#iqr) | `m.f64.iqr(data, kind)` | `number` |
| [`weightedQuantile`](#weightedquantile) | `m.f64.weightedQuantile(data, weights, p)` | `number` |
| [`weightedQuantileSorted`](#weightedquantilesorted) | `m.f64.weightedQuantileSorted(sorted, weights, p)` | `number` |
| [`weightedMedian`](#weightedmedian) | `m.f64.weightedMedian(data, weights)` | `number` |
| [`mad`](#mad) | `m.f64.mad(data)` | `number` |
| [`madNormal`](#madnormal) | `m.f64.madNormal(data)` | `number` |
| [`sn`](#sn) | `m.f64.sn(data)` | `number` |
| [`qn`](#qn) | `m.f64.qn(data)` | `number` |
| [`wilcoxon`](#wilcoxon) | `m.f64.wilcoxon(data, zero, alternative, method, continuity)` | `TestResult` |
| [`kolmogorovSf`](#kolmogorovsf) | `m.f64.kolmogorovSf(x)` | `number` |
| [`kuiperSf`](#kuipersf) | `m.f64.kuiperSf(x)` | `number` |
| [`kolmogorovExactSf`](#kolmogorovexactsf) | `m.f64.kolmogorovExactSf(n, d)` | `number` |
| [`ksOneSample`](#ksonesample) | `m.f64.ksOneSample(cdfValues, method)` | `TestResult` |
| [`ksTwoSample`](#kstwosample) | `m.f64.ksTwoSample(x, y, method)` | `TestResult` |
| [`kuiperOneSample`](#kuiperonesample) | `m.f64.kuiperOneSample(cdfValues)` | `TestResult` |
| [`kuiperTwoSample`](#kuipertwosample) | `m.f64.kuiperTwoSample(x, y)` | `TestResult` |
| [`andersonDarlingSf`](#andersondarlingsf) | `m.f64.andersonDarlingSf(x, copies)` | `number` |
| [`andersonDarlingSfAt`](#andersondarlingsfat) | `m.f64.andersonDarlingSfAt(x, copies, c)` | `number` |
| [`andersonDarlingOneSample`](#andersondarlingonesample) | `m.f64.andersonDarlingOneSample(cdfValues)` | `TestResult` |
| [`andersonDarlingKSample`](#andersondarlingksample) | `m.f64.andersonDarlingKSample(data, sizes)` | `AdKSampleResult` |
| [`kaplanMeier`](#kaplanmeier) | `m.f64.kaplanMeier(values, detected, censoring)` | `KaplanMeier` |
| [`kaplanMeierAt`](#kaplanmeierat) | `m.f64.kaplanMeierAt(t, stepsValues, stepsCdf, belowFirst)` | `number` |
| [`kaplanMeierQuantile`](#kaplanmeierquantile) | `m.f64.kaplanMeierQuantile(p, stepsValues, stepsCdf, belowFirst)` | `number` |
| [`kaplanMeierMean`](#kaplanmeiermean) | `m.f64.kaplanMeierMean(values, detected, censoring)` | `KaplanMeierMean` |
| [`kaplanMeierInterval`](#kaplanmeierinterval) | `m.f64.kaplanMeierInterval(cdf, variance, censoring, level)` | `CensoredInterval` |
| [`logrankTest`](#logranktest) | `m.f64.logrankTest(x, xDetected, y, yDetected, censoring, weight, alternative)` | `LogrankResult` |
| [`generalizedKendall`](#generalizedkendall) | `m.f64.generalizedKendall(x, xDetected, xCensoring, y, yDetected, yCensoring, alternative)` | `CensoredKendall` |
| [`ratioOfMeans`](#ratioofmeans) | `m.f64.ratioOfMeans(x, y, variances, confidence)` | `RatioOfMeansResult` |
| [`ratioOfMeansFromSummary`](#ratioofmeansfromsummary) | `m.f64.ratioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)` | `RatioOfMeansResult` |
| [`ratioOfMeansPaired`](#ratioofmeanspaired) | `m.f64.ratioOfMeansPaired(x, y, confidence)` | `RatioOfMeansResult` |
| [`describeSample`](#describesample) | `m.f64.describeSample(data, confidence)` | `SampleSummary` |
| [`compareTwoGroups`](#comparetwogroups) | `m.f64.compareTwoGroups(x, y, confidence)` | `GroupComparison` |
| [`comparePaired`](#comparepaired) | `m.f64.comparePaired(before, after, confidence)` | `PairedComparison` |
| [`tTestOneSample`](#ttestonesample) | `m.f64.tTestOneSample(x, mu0, confidence)` | `TTestResult` |
| [`tTestTwoSample`](#ttesttwosample) | `m.f64.tTestTwoSample(x, y, variances, confidence)` | `TTestResult` |
| [`tTestPaired`](#ttestpaired) | `m.f64.tTestPaired(x, y, confidence)` | `TTestResult` |
| [`tTestOneSampleFromSummary`](#ttestonesamplefromsummary) | `m.f64.tTestOneSampleFromSummary(mean, sd, n, mu0, confidence)` | `TTestResult` |
| [`tTestTwoSampleFromSummary`](#ttesttwosamplefromsummary) | `m.f64.tTestTwoSampleFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)` | `TTestResult` |
| [`cohenD`](#cohend) | `m.f64.cohenD(x, y)` | `number` |
| [`hedgesG`](#hedgesg) | `m.f64.hedgesG(x, y)` | `number` |
| [`anovaOneWay`](#anovaoneway) | `m.f64.anovaOneWay(groups)` | `AnovaResult` |
| [`anovaOneWayFromSummary`](#anovaonewayfromsummary) | `m.f64.anovaOneWayFromSummary(n, mean, sd)` | `AnovaResult` |
| [`kruskalWallis`](#kruskalwallis) | `m.f64.kruskalWallis(groups)` | `KruskalWallisResult` |
| [`fTestVariances`](#ftestvariances) | `m.f64.fTestVariances(x, y)` | `FTestResult` |
| [`levene`](#levene) | `m.f64.levene(groups, centre, trim)` | `LeveneResult` |
| [`brownForsythe`](#brownforsythe) | `m.f64.brownForsythe(groups)` | `LeveneResult` |
| [`bartlett`](#bartlett) | `m.f64.bartlett(groups)` | `BartlettResult` |
| [`bartlettFromSummary`](#bartlettfromsummary) | `m.f64.bartlettFromSummary(n, variance)` | `BartlettResult` |
| [`chiSquareIndependence`](#chisquareindependence) | `m.f64.chiSquareIndependence(table, rows, cols, yates)` | `CategoricalTest` |
| [`expectedCounts`](#expectedcounts) | `m.f64.expectedCounts(table, rows, cols)` | `number[]` |
| [`chiSquareGof`](#chisquaregof) | `m.f64.chiSquareGof(observed, expected, estimatedParameters)` | `CategoricalTest` |
| [`chiSquareGofUniform`](#chisquaregofuniform) | `m.f64.chiSquareGofUniform(observed)` | `CategoricalTest` |
| [`gTestGof`](#gtestgof) | `m.f64.gTestGof(observed, expected, estimatedParameters)` | `CategoricalTest` |
| [`gTestIndependence`](#gtestindependence) | `m.f64.gTestIndependence(table, rows, cols)` | `CategoricalTest` |
| [`cramersV`](#cramersv) | `m.f64.cramersV(table, rows, cols)` | `number` |
| [`phiCoefficient`](#phicoefficient) | `m.f64.phiCoefficient(a, b, c, d)` | `number` |
| [`mcnemar`](#mcnemar) | `m.f64.mcnemar(b, c, exact)` | `TestResult` |
| [`pAdjust`](#padjust) | `m.f64.pAdjust(p, method)` | `number[]` |
| [`reject`](#reject) | `m.f64.reject(p, alpha, method)` | `RejectResult` |
| [`binWidthSturges`](#binwidthsturges) | `m.f64.binWidthSturges(data)` | `number` |
| [`binWidthScott`](#binwidthscott) | `m.f64.binWidthScott(data)` | `number` |
| [`binWidthFreedmanDiaconis`](#binwidthfreedmandiaconis) | `m.f64.binWidthFreedmanDiaconis(data)` | `number` |
| [`bandwidthScott`](#bandwidthscott) | `m.f64.bandwidthScott(data)` | `number` |
| [`bandwidthSilverman`](#bandwidthsilverman) | `m.f64.bandwidthSilverman(data)` | `number` |
| [`kdeGaussian`](#kdegaussian) | `m.f64.kdeGaussian(data, bandwidth, at)` | `number` |
| [`kdeGaussianCdf`](#kdegaussiancdf) | `m.f64.kdeGaussianCdf(data, bandwidth, at)` | `number` |
| [`autocovarianceBiased`](#autocovariancebiased) | `m.f64.autocovarianceBiased(data, max_lag)` | `number[]` |
| [`autocovarianceUnbiased`](#autocovarianceunbiased) | `m.f64.autocovarianceUnbiased(data, max_lag)` | `number[]` |
| [`autocorrelationBiased`](#autocorrelationbiased) | `m.f64.autocorrelationBiased(data, max_lag)` | `number[]` |
| [`autocorrelationUnbiased`](#autocorrelationunbiased) | `m.f64.autocorrelationUnbiased(data, max_lag)` | `number[]` |
| [`ljungBox`](#ljungbox) | `m.f64.ljungBox(data, max_lag)` | `number` |

### `sortValues`

- **In plain words:** Put measurements in order from smallest to largest. Use this before you inspect a list or call a function that needs sorted values.

- **Call:** `m.f64.sortValues(data)` for double precision. `m.f32.sortValues(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; zero or more finite values, subject to the count limit in the rules for all functions. |

- **Result:** `number[]`. No value; it sorts `data` in place, with negative zero before positive zero.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.sortValues([4, 1, 3, 2]));
  // => 1,2,3,4
  ```

- **Method:** Check the input, then sort by the total order of floating-point values.

### `median`

- **In plain words:** Find a typical middle value. Use this when a few very large or small measurements could distort an average.

- **Call:** `m.f64.median(data)` for double precision. `m.f32.median(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |

- **Result:** `number`. The median in U; it sorts `data` in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.median([4, 1, 3, 2]));
  // => 2.5
  ```

- **Method:** Sort the data and select the middle value or the midpoint of the two middle values.

### `rank`

- **In plain words:** Find where each measurement stands in a sorted list. Choose how equal values share their positions.

- **Call:** `m.f64.rank(data, method)` for double precision. `m.f32.rank(data, method)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `method` | `number` | none | How equal values share ranks. 0 is average, 1 is min, 2 is max, 3 is dense, 4 is ordinal. | A number code. See Meaning. |

- **Result:** `number[]`. No return value; `out[..n]` holds unit-free ranks starting at 1, and `order[..n]` holds sorted input positions. Data stay unchanged. Average shares the mean rank; Min and Max share the end ranks; Dense uses consecutive group ranks; Ordinal breaks ties by input position.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Either output buffer is too short. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.rank([4, 1, 3, 2], 0));
  // => 4,1,3,2
  ```

- **Method:** Sort input positions and assign ranks to each group of equal values.

### `quantile`

- **In plain words:** Find a value at a chosen point in a sorted sample. Use this for a delivery-time percentile or a lower or upper quartile.

- **Call:** `m.f64.quantile(data, p, kind)` for double precision. `m.f32.quantile(data, p, kind)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `p` | `number` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |
  | `kind` | `number` | none | The quantile rule. 0 through 8 select Hyndman-Fan types 1 through 9. | A number code. See Meaning. |

- **Result:** `number`. A quantile in U. It sorts `data` in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The probability is invalid. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.quantile([4, 1, 3, 2], 0.75, 6));
  // => 3.25
  ```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `quantileSorted`

- **In plain words:** Find a percentile when your measurements are already in order. This avoids sorting them again.

- **Call:** `m.f64.quantileSorted(sorted, p, kind)` for double precision. `m.f32.quantileSorted(sorted, p, kind)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sorted` | `Slice` | unit of the data | The values, already in ascending order. | values in U; at least one finite value, subject to the count limit in the rules for all functions. Values must be in increasing order. |
  | `p` | `number` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |
  | `kind` | `number` | none | The quantile rule. 0 through 8 select Hyndman-Fan types 1 through 9. | A number code. See Meaning. |

- **Result:** `number`. A quantile in U. The input stays unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The probability is invalid. The input is not in increasing order. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.quantileSorted([1, 2, 3, 4], 0.75, 6));
  // => 3.25
  ```

- **Method:** Select or interpolate sorted values using the chosen Hyndman-Fan rule.

### `iqr`

- **In plain words:** Measure the width of the middle half of your measurements. Use this to describe spread when extreme values are a concern.

- **Call:** `m.f64.iqr(data, kind)` for double precision. `m.f32.iqr(data, kind)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `kind` | `number` | none | The quantile rule. 0 through 8 select Hyndman-Fan types 1 through 9. | A number code. See Meaning. |

- **Result:** `number`. The interquartile range in U; it sorts `data` in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.iqr([4, 1, 3, 2], 6));
  // => 1.5
  ```

- **Method:** Subtract the lower quartile from the upper quartile using the chosen rule.

### `weightedQuantile`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `m.f64.weightedQuantile(data, weights, p)` for double precision. `m.f32.weightedQuantile(data, weights, p)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `weights` | `Slice` | none | One weight for each value. | unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |
  | `p` | `number` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |

- **Result:** `number`. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. A weight rule is broken. The probability is invalid. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.weightedQuantile([4, 1, 3, 2], [1, 2, 1, 2], 0.75));
  // => 3
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weightedQuantileSorted`

- **In plain words:** Find a percentile when observations have different weights. Use this when some observations must count more than others.

- **Call:** `m.f64.weightedQuantileSorted(sorted, weights, p)` for double precision. `m.f32.weightedQuantileSorted(sorted, weights, p)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sorted` | `Slice` | unit of the data | The values, already in ascending order. | values in U; at least one finite value, subject to the count limit in the rules for all functions. Values must be in increasing order. |
  | `weights` | `Slice` | none | One weight for each value. | unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |
  | `p` | `number` | none | The probability of the quantile. | a unit-free fraction; finite and in [0, 1]. |

- **Result:** `number`. A selected data value in U; zero-weight values are never selected. Both inputs stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. A weight rule is broken. The probability is invalid. Values are not sorted. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.weightedQuantileSorted([1, 2, 3, 4], [1, 2, 1, 2], 0.75));
  // => 4
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction.

### `weightedMedian`

- **In plain words:** Find a middle value when observations have different weights. Use this when some observations must count more than others.

- **Call:** `m.f64.weightedMedian(data, weights)` for double precision. `m.f32.weightedMedian(data, weights)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `weights` | `Slice` | none | One weight for each value. | unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |

- **Result:** `number`. A selected data value in U; zero-weight values are never selected. It sorts data and matching weights in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. A weight rule is broken. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.weightedMedian([4, 1, 3, 2], [1, 2, 1, 2]));
  // => 2
  ```

- **Method:** Select the first positive-weight value whose accumulated weight reaches the requested fraction of one half.

### `mean`

- **In plain words:** Find the average measurement. Use this to describe the overall level when all observations should count equally.

- **Call:** `m.f64.mean(data)` for double precision. `m.f32.mean(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |

- **Result:** `number`. The arithmetic mean in U; data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.mean([4, 1, 3, 2]));
  // => 2.5
  ```

- **Method:** Sum with rounding compensation and correct the mean in a second pass.

### `variance`

- **In plain words:** Measure how widely your measurements vary around their average. Use the corrected choice to estimate spread in a larger population.

- **Call:** `m.f64.variance(data, bias)` for double precision. `m.f32.variance(data, bias)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. With `Corrected`, at least 2 values are required. |
  | `bias` | `number` | none | 0 gives the biased form. 1 gives the corrected form. | A number code. See Meaning. |

- **Result:** `number`. The variance in U squared; constant data give zero. Data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.variance([4, 1, 3, 2], 1));
  // => 1.6666666666666667
  ```

- **Method:** Use corrected two-pass squared distances from the mean.

### `skewness`

- **In plain words:** Check whether one side of your measurements stretches farther than the other. Use this to describe an uneven distribution.

- **Call:** `m.f64.skewness(data, bias)` for double precision. `m.f32.skewness(data, bias)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. With `Corrected`, at least 3 values are required. |
  | `bias` | `number` | none | 0 gives the biased form. 1 gives the corrected form. | A number code. See Meaning. |

- **Result:** `number`. Unit-free skewness; positive values indicate a longer upper side. Data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. Zero spread prevents this result. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.skewness([4, 1, 3, 2], 1));
  // => 0
  ```

- **Method:** Use scaled third and second moments, with the selected bias adjustment.

### `kurtosis`

- **In plain words:** Measure how strongly the tails of your measurements differ from a bell-shaped distribution. Use this to describe the influence of unusually distant values.

- **Call:** `m.f64.kurtosis(data, bias)` for double precision. `m.f32.kurtosis(data, bias)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. With `Corrected`, at least 4 values are required. |
  | `bias` | `number` | none | 0 gives the biased form. 1 gives the corrected form. | A number code. See Meaning. |

- **Result:** `number`. Unit-free excess kurtosis; a normal distribution has reference value zero. Data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. Zero spread prevents this result. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.kurtosis([4, 1, 3, 2], 1));
  // => -1.200000000000001
  ```

- **Method:** Use scaled fourth and second moments, with the selected bias adjustment.

### `weightedMean`

- **In plain words:** Find an average when observations have different weights. Use this when some measurements must contribute more than others.

- **Call:** `m.f64.weightedMean(data, weights)` for double precision. `m.f32.weightedMean(data, weights)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `weights` | `Slice` | none | One weight for each value. | unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |

- **Result:** `number`. The weighted mean in U. Data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.weightedMean([4, 1, 3, 2], [1, 2, 1, 2]));
  // => 2.1666666666666665
  ```

- **Method:** Use compensated weighted sums and a second correction pass.

### `weightedVariance`

- **In plain words:** Measure spread when observations have different weights. Use this to describe the supplied weighted data without a sample correction.

- **Call:** `m.f64.weightedVariance(data, weights)` for double precision. `m.f32.weightedVariance(data, weights)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `weights` | `Slice` | none | One weight for each value. | unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |

- **Result:** `number`. The weighted variance in U squared. Data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.weightedVariance([4, 1, 3, 2], [1, 2, 1, 2]));
  // => 1.1388888888888888
  ```

- **Method:** Divide the weighted squared distances from the weighted mean by the total weight.

### `weightedVarianceFrequency`

- **In plain words:** Estimate spread when weights describe how often observations occur. Use this for data collected as values and counts.

- **Call:** `m.f64.weightedVarianceFrequency(data, weights)` for double precision. `m.f32.weightedVarianceFrequency(data, weights)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `weights` | `Slice` | none | One weight for each value. | unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. Real, noninteger weights are also accepted. |

- **Result:** `number`. The weighted variance in U squared. Data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. The total weight is at most one. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.weightedVarianceFrequency([4, 1, 3, 2], [1, 2, 1, 2]));
  // => 1.3666666666666667
  ```

- **Method:** Divide weighted squared distances by the total weight minus one.

### `weightedVarianceReliability`

- **In plain words:** Estimate spread when weights describe the relative reliability of measurements. Use this when more reliable measurements have more influence.

- **Call:** `m.f64.weightedVarianceReliability(data, weights)` for double precision. `m.f32.weightedVarianceReliability(data, weights)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `weights` | `Slice` | none | One weight for each value. | unit-free contributions, one per data value; finite and nonnegative, with a positive finite sum. |

- **Result:** `number`. The weighted variance in U squared. Data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. A weight rule is broken. The corrected denominator is nonpositive or nonfinite, including when only one weight is nonzero. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.weightedVarianceReliability([4, 1, 3, 2], [1, 2, 1, 2]));
  // => 1.5769230769230769
  ```

- **Method:** Adjust the weighted variance denominator using the sum of squared weights.

### `trimmedMean`

- **In plain words:** Find an average after removing the smallest and largest observations. Use this to reduce the effect of extreme values.

- **Call:** `m.f64.trimmedMean(data, proportion)` for double precision. `m.f32.trimmedMean(data, proportion)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `proportion` | `number` | none | The share of values to treat at each end. | unit-free fraction to cut from each end; finite, at least 0 and below 0.5. |

- **Result:** `number`. A mean in U; it sorts `data` in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. The cut proportion is invalid. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.trimmedMean([4, 1, 3, 2], 0.25));
  // => 2.5
  ```

- **Method:** Sort and remove the chosen count at each end before averaging.

### `winsorizedMean`

- **In plain words:** Find an average after limiting the effect of the smallest and largest observations. Use this when you want to keep the observation count.

- **Call:** `m.f64.winsorizedMean(data, proportion)` for double precision. `m.f32.winsorizedMean(data, proportion)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |
  | `proportion` | `number` | none | The share of values to treat at each end. | unit-free fraction to cut from each end; finite, at least 0 and below 0.5. |

- **Result:** `number`. A mean in U; it sorts `data` in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. The cut proportion is invalid. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.winsorizedMean([4, 1, 3, 2], 0.25));
  // => 2.5
  ```

- **Method:** Sort and replace each tail value by the nearest retained value before averaging.

### `hodgesLehmann`

- **In plain words:** Find a typical value from the centres of pairs of observations. Use this as an alternative to the mean when extremes are a concern.

- **Call:** `m.f64.hodgesLehmann(data)` for double precision. `m.f32.hodgesLehmann(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |

- **Result:** `number`. The median of all pair midpoints in U, including each value paired with itself; data stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The pair count overflows or reaches the count limit in the rules for all functions, or scratch is too short. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.hodgesLehmann([4, 1, 3, 2]));
  // => 2.5
  ```

- **Method:** Build all pair midpoints in scratch and take their median.

### `hodgesLehmannShift`

- **In plain words:** Estimate how far one group lies above another. Use this to describe a difference in typical values with less influence from extremes.

- **Call:** `m.f64.hodgesLehmannShift(x, y)` for double precision. `m.f32.hodgesLehmannShift(x, y)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | nonempty finite samples in the same unit U, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | nonempty finite samples in the same unit U, under the count limit in the rules for all functions. |

- **Result:** `number`. The median difference x minus y in U; a positive value places x above y. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. The difference count overflows or reaches the count limit in the rules for all functions, a difference is nonfinite, or scratch is too short. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.hodgesLehmannShift([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10]));
  // => -0.5
  ```

- **Method:** Form all cross-sample differences and take their median.

### `mad`

- **In plain words:** Measure a typical distance from the middle of your observations. Use this for spread when a few extreme values could dominate variance.

- **Call:** `m.f64.mad(data)` for double precision. `m.f32.mad(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |

- **Result:** `number`. A nonnegative spread in U. It sorts `data` in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.mad([4, 1, 3, 2]));
  // => 1
  ```

- **Method:** Take the median of absolute distances from the sample median.

### `madNormal`

- **In plain words:** Measure spread with less influence from extremes, on the standard-deviation scale of bell-shaped data. Use this when you want to compare that spread with a standard deviation.

- **Call:** `m.f64.madNormal(data)` for double precision. `m.f32.madNormal(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least one finite value, subject to the count limit in the rules for all functions. |

- **Result:** `number`. A nonnegative spread in U. It sorts `data` in place.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.madNormal([4, 1, 3, 2]));
  // => 1.4826022185056018
  ```

- **Method:** Multiply the median absolute deviation by MAD_NORMAL.

### `sn`

- **In plain words:** Measure spread from typical distances between observations. Use this when extreme values and an uneven distribution make distance from one centre less useful.

- **Call:** `m.f64.sn(data)` for double precision. `m.f32.sn(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least two finite value, subject to the count limit in the rules for all functions. |

- **Result:** `number`. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.sn([4, 1, 3, 2]));
  // => 1.1925985531232084
  ```

- **Method:** Take the lower median of the upper medians of pair distances and multiply by SN_NORMAL.

### `qn`

- **In plain words:** Measure spread from the smaller distances between pairs of observations. Use this as another spread measure that resists extreme values.

- **Call:** `m.f64.qn(data)` for double precision. `m.f32.qn(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | values in U; at least two finite value, subject to the count limit in the rules for all functions. |

- **Result:** `number`. A nonnegative spread in U. Data stay unchanged; no small-sample correction is applied.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The calculated result is not finite. The scratch size overflows or scratch is too short. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.qn([4, 1, 3, 2]));
  // => 2.219144465985076
  ```

- **Method:** Select pair distance number h * (h - 1) / 2, with h = floor(n / 2) + 1, and multiply by QN_NORMAL.

### `mannWhitney`

- **In plain words:** Check whether values in one independent group tend to be larger than values in another. Use this to compare two groups without assuming a bell-shaped distribution.

- **Call:** `m.f64.mannWhitney(x, y, alternative, method, continuity)` for double precision. `m.f32.mannWhitney(x, y, alternative, method, continuity)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | nonempty finite independent samples in the same unit U, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | nonempty finite independent samples in the same unit U, under the count limit in the rules for all functions. |
  | `alternative` | `number` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `method` | `number` | none | 0 uses the exact method. 1 uses the normal approximation. | A number code. See Meaning. |
  | `continuity` | `boolean / number` | none | The half-step correction for an approximation. | A number code. See Meaning. |

- **Result:** `TestResult`. A `TestResult`: unit-free U statistic of the first sample and a p-value in [0, 1]. Inputs stay unchanged. Fields: `statistic` (number, the test statistic) and `p_value` (number from 0 to 1, no unit).

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. The pooled count is not exact, storage sizes overflow, or scratch is too short. Exact rejects pooled ties and a combination count C(m + n, m) above 2^(precision bits - 2), with 24 bits for f32 and 53 for f64. The approximation fails if rank variance is zero. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.mannWhitney([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10], 0, 0, false)));
  // => {"statistic":12,"p_value":1}
  ```

- **Method:** Sum pooled ranks of x, then use exact outcome counts or a tie-adjusted normal approximation.

### `wilcoxon`

- **In plain words:** Check whether paired measurements tend to increase or decrease. Use this for before-and-after differences from the same subjects.

- **Call:** `m.f64.wilcoxon(data, zero, alternative, method, continuity)` for double precision. `m.f32.wilcoxon(data, zero, alternative, method, continuity)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `data` | `Slice` | unit of the data | The values to describe. | finite paired differences in U, at least one, under the count limit in the rules for all functions. |
  | `zero` | `number` | none | How to treat zero differences. 0 is Wilcox, 1 is Pratt, 2 is Zsplit. | A number code. See Meaning. |
  | `alternative` | `number` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |
  | `method` | `number` | none | 0 uses the exact method. 1 uses the normal approximation. | A number code. See Meaning. |
  | `continuity` | `boolean / number` | none | The half-step correction for an approximation. | A number code. See Meaning. |

- **Result:** `TestResult`. A `TestResult`: the unit-free sum T+ of positive ranks for every alternative, and a p-value in [0, 1]. Data stay unchanged. Fields: `statistic` (number, the test statistic) and `p_value` (number from 0 to 1, no unit).

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Scratch is too short or its size overflows. Exact rejects ranked zeros, equal absolute differences, or r at least 24 for f32 or 53 for f64. Wilcox fails if all differences are zero; the approximation fails if its variance is zero. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.wilcoxon([1.5, -2.25, 3.5, 4, -0.5, 5.25], 1, 0, 0, false)));
  // => {"statistic":17,"p_value":0.21875}
  ```

- **Method:** Rank absolute differences, add positive ranks, and use exact sign counts or a tie-adjusted normal approximation.

### `binWidthSturges`

- **In plain words:** Suggest a histogram bin width from the range and the count (Sturges rule). Use it for a quick first look at roughly normal data.

- **Call:** `m.f64.binWidthSturges(data)` for double precision. `m.f32.binWidthSturges(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in unit of the data. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.binWidthSturges([2, 4, 4, 4, 5, 5, 7, 9])));
  // => 1.75
  ```

### `binWidthScott`

- **In plain words:** Suggest a histogram bin width from the standard deviation (Scott rule). Use it for smooth, roughly normal data.

- **Call:** `m.f64.binWidthScott(data)` for double precision. `m.f32.binWidthScott(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in unit of the data. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.binWidthScott([2, 4, 4, 4, 5, 5, 7, 9])));
  // => 3.7318544713256534
  ```

### `binWidthFreedmanDiaconis`

- **In plain words:** Suggest a histogram bin width from the interquartile range (Freedman and Diaconis rule). Use it when outliers may be present.

- **Call:** `m.f64.binWidthFreedmanDiaconis(data)` for double precision. `m.f32.binWidthFreedmanDiaconis(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in unit of the data. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.binWidthFreedmanDiaconis([2, 4, 4, 4, 5, 5, 7, 9])));
  // => 1.5
  ```

### `bandwidthScott`

- **In plain words:** Suggest a kernel bandwidth by the rule of Scott.

- **Call:** `m.f64.bandwidthScott(data)` for double precision. `m.f32.bandwidthScott(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in unit of the data. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.bandwidthScott([2, 4, 4, 4, 5, 5, 7, 9])));
  // => 1.4106132917857288
  ```

### `bandwidthSilverman`

- **In plain words:** Suggest a kernel bandwidth by the normal-reference rule of Silverman.

- **Call:** `m.f64.bandwidthSilverman(data)` for double precision. `m.f32.bandwidthSilverman(data)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in unit of the data. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.bandwidthSilverman([2, 4, 4, 4, 5, 5, 7, 9])));
  // => 1.4941552291597884
  ```

### `kdeGaussian`

- **In plain words:** Estimate the probability density at one point with a Gaussian kernel.

- **Call:** `m.f64.kdeGaussian(data, bandwidth, at)` for double precision. `m.f32.kdeGaussian(data, bandwidth, at)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in 1 / unit of the data. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kdeGaussian([2, 4, 4, 4, 5, 5, 7, 9], 1.5, 5)));
  // => 0.16546880038190842
  ```

### `kdeGaussianCdf`

- **In plain words:** Estimate the cumulative probability at one point with a Gaussian kernel.

- **Call:** `m.f64.kdeGaussianCdf(data, bandwidth, at)` for double precision. `m.f32.kdeGaussianCdf(data, bandwidth, at)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in none (0 to 1). `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kdeGaussianCdf([2, 4, 4, 4, 5, 5, 7, 9], 1.5, 5)));
  // => 0.5393517319630637
  ```

### `autocovarianceBiased`

- **In plain words:** Covariance of the series with itself at lags 0 to max_lag, divided by n.

- **Call:** `m.f64.autocovarianceBiased(data, max_lag)` for double precision. `m.f32.autocovarianceBiased(data, max_lag)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in unit of the data squared. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** an array of max_lag + 1 numbers.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.autocovarianceBiased([2, 4, 4, 4, 5, 5, 7, 9], 3)));
  // => [4,1.625,0.5,0.125]
  ```

### `autocovarianceUnbiased`

- **In plain words:** Covariance of the series with itself at lags 0 to max_lag, divided by n - lag.

- **Call:** `m.f64.autocovarianceUnbiased(data, max_lag)` for double precision. `m.f32.autocovarianceUnbiased(data, max_lag)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in unit of the data squared. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** an array of max_lag + 1 numbers.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.autocovarianceUnbiased([2, 4, 4, 4, 5, 5, 7, 9], 3)));
  // => [4,1.8571428571428572,0.6666666666666666,0.2]
  ```

### `autocorrelationBiased`

- **In plain words:** Autocorrelation at lags 0 to max_lag, with the biased covariance. Lag 0 is 1.

- **Call:** `m.f64.autocorrelationBiased(data, max_lag)` for double precision. `m.f32.autocorrelationBiased(data, max_lag)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in none. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** an array of max_lag + 1 numbers.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.autocorrelationBiased([2, 4, 4, 4, 5, 5, 7, 9], 3)));
  // => [1,0.40625,0.125,0.03125]
  ```

### `autocorrelationUnbiased`

- **In plain words:** Autocorrelation at lags 0 to max_lag, with the unbiased covariance. Lag 0 is 1.

- **Call:** `m.f64.autocorrelationUnbiased(data, max_lag)` for double precision. `m.f32.autocorrelationUnbiased(data, max_lag)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in none. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** an array of max_lag + 1 numbers.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.autocorrelationUnbiased([2, 4, 4, 4, 5, 5, 7, 9], 3)));
  // => [1,0.4642857142857143,0.16666666666666666,0.05]
  ```

### `ljungBox`

- **In plain words:** Ljung-Box statistic for the first max_lag autocorrelations. Use it to check a series for serial correlation.

- **Call:** `m.f64.ljungBox(data, max_lag)` for double precision. `m.f32.ljungBox(data, max_lag)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; the result is in none. `bandwidth` must be above 0, `at` is finite, `max_lag` is a whole number below the count of values (ljungBox: at least 1).

- **Result:** a number.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `bandwidth`, `at` or `max_lag`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.ljungBox([2, 4, 4, 4, 5, 5, 7, 9], 3)));
  // => 2.1101190476190474
  ```

### `linearFit`

- **In plain words:** Straight-line fit of y on x: slope, intercept, their errors, r squared and the slope test.

- **Call:** `m.f64.linearFit(x, y)` for double precision. `m.f32.linearFit(x, y)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `x` and `y` are `Slice`s of finite numbers with the same length, at least 3, and `x` not constant. `slope` is in y per x, `intercept` and `residual_sd` in the unit of y, `r_squared` has no unit, `df` is the count of residual degrees of freedom.

- **Result:** an object with `slope`, `intercept`, `slope_se`, `intercept_se`, `covariance`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`x` or `y`; `no_value` for a constant `y`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.linearFit([1, 2, 3, 4, 5, 6], [2.5, 4.5, 6.5, 8, 10.5, 12])));
  // => {"slope":1.9142857142857144,"intercept":0.6333333333333329,"slope_se":0.05408484138857404,"intercept_se":0.21063019575806166,"covariance":-0.01023809523809524,"r_squared":0.9968171724648408,"residual_sd":0.2262531241562781,"t_slope":35.39412643429007,"p_slope":0.000003802934311591657,"df":4}
  ```

### `linearFitWeighted`

- **In plain words:** Weighted straight-line fit of y on x. The weights are non-negative.

- **Call:** `m.f64.linearFitWeighted(x, y, weights)` for double precision. `m.f32.linearFitWeighted(x, y, weights)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** As `linearFit`; `weights` is a `Slice` of non-negative finite numbers with the length of `x`, not all 0.

- **Result:** an object with the fields of `linearFit`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`x`, `y` or `weights`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.linearFitWeighted([1, 2, 3, 4, 5, 6], [2.5, 4.5, 6.5, 8, 10.5, 12], [1, 1, 2, 2, 1, 1])));
  // => {"slope":1.9027777777777777,"intercept":0.6527777777777786,"slope_se":0.0644001284409424,"intercept_se":0.2452283830973552,"covariance":-0.014515817901234568,"r_squared":0.9954388756298064,"residual_sd":0.27322660517925,"t_slope":29.54617985774212,"p_slope":0.000007813337465812345,"df":4}
  ```

### `linearFitOrigin`

- **In plain words:** Fit of a line through the origin: slope, error, r squared and the slope test.

- **Call:** `m.f64.linearFitOrigin(x, y)` for double precision. `m.f32.linearFitOrigin(x, y)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `x` and `y` are `Slice`s of finite numbers with the same length, at least 2; `x` is not all 0. `slope` is in y per x.

- **Result:** an object with `slope`, `slope_se`, `r_squared`, `residual_sd`, `t_slope`, `p_slope` and `df`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`x` or `y`; `no_value` when `y` is all 0.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.linearFitOrigin([1, 2, 3, 4, 5, 6], [2.5, 4.5, 6.5, 8, 10.5, 12])));
  // => {"slope":2.0604395604395602,"slope_se":0.03830423089655687,"r_squared":0.9982749808331204,"residual_sd":0.3653990743235176,"t_slope":53.791435363991894,"p_slope":4.1988601465824997e-8,"df":5}
  ```

### `linearBand`

- **In plain words:** Fitted value at one x with confidence and prediction limits.

- **Call:** `m.f64.linearBand(x, y, at, level)` for double precision. `m.f32.linearBand(x, y, at, level)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `x` and `y` as in `linearFit`; `at` is a finite number in the unit of x; `level` is above 0 and below 1. The results are in the unit of y.

- **Result:** an object with `estimate`, `conf_lower`, `conf_upper`, `pred_lower` and `pred_upper`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`x`, `y`, `at` or `level`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.linearBand([1, 2, 3, 4, 5, 6], [2.5, 4.5, 6.5, 8, 10.5, 12], 3.5, 0.95)));
  // => {"estimate":7.333333333333333,"conf_lower":7.0768801757113495,"conf_upper":7.5897864909553165,"pred_lower":6.6548220553283155,"pred_upper":8.01184461133835}
  ```

### `polyFit`

- **In plain words:** Polynomial fit in powers of x minus the center.

- **Call:** `m.f64.polyFit(x, y, degree, center)` for double precision. `m.f32.polyFit(x, y, degree, center)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `x` and `y` as in `linearFit` with more than `degree + 1` points; `degree` is a whole number; `center` is finite, in the unit of x. `coef[k]` is in y per x to the power k.

- **Result:** an object with `coef` and `se` (arrays of degree + 1 numbers, lowest power first), `r_squared`, `residual_sd` and `df`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`x`, `y`, `degree` or `center`; `no_value` for a rank deficient design.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.polyFit([1, 2, 3, 4, 5, 6], [2.5, 4.5, 6.5, 8, 10.5, 12], 2, 3.5)));
  // => {"coef":[7.359375,1.914285714285713,-0.008928571428571393],"se":[0.16290157569248745,0.06199626936329299,0.04244594401430252],"r_squared":0.9968634344929682,"residual_sd":0.2593490018525321,"df":3}
  ```

### `multiFit`

- **In plain words:** Multiple linear fit of a row-major design matrix.

- **Call:** `m.f64.multiFit(design, y, columns)` for double precision. `m.f32.multiFit(design, y, columns)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `design` is a `Slice` of n times `columns` finite numbers, row by row; `y` has n values with n above `columns`; `columns` is a whole number above 0. Add a column of 1 for an intercept.

- **Result:** an object with `coef` and `se` (arrays of `columns` numbers), `r_squared`, `residual_sd` and `df`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`design`, `y` or `columns`; `no_value` for a rank deficient design.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.multiFit([1, 1, 1, 2, 1, 3, 1, 4, 1, 5, 1, 6], [2.5, 4.5, 6.5, 8, 10.5, 12], 2)));
  // => {"coef":[0.633333333333331,1.9142857142857146],"se":[0.21063019575806186,0.054084841388574084],"r_squared":0.9968171724648408,"residual_sd":0.22625312415627824,"df":4}
  ```

### `theilSen`

- **In plain words:** Theil-Sen line with a slope range at a confidence level.

- **Call:** `m.f64.theilSen(x, y, level)` for double precision. `m.f32.theilSen(x, y, level)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `x` and `y` as in `linearFit`, at least 2 points, `x` not constant; `level` is above 0 and below 1. `slope`, `slope_lower` and `slope_upper` are in y per x.

- **Result:** an object with `slope`, `intercept`, `slope_lower` and `slope_upper`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`x`, `y` or `level`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.theilSen([1, 2, 3, 4, 5, 6], [2.5, 4.5, 6.5, 8, 10.5, 12], 0.9)));
  // => {"slope":2,"intercept":0.5,"slope_lower":1.8333333333333333,"slope_upper":2}
  ```

### `histogramCounts`

- **In plain words:** Histogram counts for the bin edges.

- **Call:** `m.f64.histogramCounts(data, edges)` for double precision. `m.f32.histogramCounts(data, edges)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; `edges` is a `Slice` of at least 2 increasing finite numbers. A bin holds its lower edge and not its upper edge, except the last bin, which holds both.

- **Result:** an object with `counts` (one count per bin) and `inside`, the number of values inside the edges.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data` or `edges`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.histogramCounts([0.5, 1.5, 1.5, 2.5, 3.5, 4.5, 2, 3], [0, 1, 2, 3, 5])));
  // => {"counts":[1,2,2,3],"inside":8}
  ```

### `histogramDensity`

- **In plain words:** Histogram density for the bin edges.

- **Call:** `m.f64.histogramDensity(data, edges)` for double precision. `m.f32.histogramDensity(data, edges)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** As `histogramCounts`. The density is in 1 per unit of the data.

- **Result:** an array with one density per bin.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data` or `edges`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.histogramDensity([0.5, 1.5, 1.5, 2.5, 3.5, 4.5, 2, 3], [0, 1, 2, 3, 5])));
  // => [0.125,0.25,0.25,0.1875]
  ```

### `histogramEqualCounts`

- **In plain words:** Histogram counts for equal bins from lo to hi.

- **Call:** `m.f64.histogramEqualCounts(data, lo, hi, bins)` for double precision. `m.f32.histogramEqualCounts(data, lo, hi, bins)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** `data` is a `Slice` of finite numbers; `lo` and `hi` are finite with `lo` below `hi`; `bins` is a whole number above 0.

- **Result:** an object with `counts` (one count per bin) and `inside`.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `lo`, `hi` or `bins`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.histogramEqualCounts([0.5, 1.5, 1.5, 2.5, 3.5, 4.5, 2, 3], 0, 5, 5)));
  // => {"counts":[1,2,2,2,1],"inside":8}
  ```

### `histogramEqualDensity`

- **In plain words:** Histogram density for equal bins from lo to hi.

- **Call:** `m.f64.histogramEqualDensity(data, lo, hi, bins)` for double precision. `m.f32.histogramEqualDensity(data, lo, hi, bins)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** As `histogramEqualCounts`. The density is in 1 per unit of the data.

- **Result:** an array with one density per bin.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `lo`, `hi` or `bins`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.histogramEqualDensity([0.5, 1.5, 1.5, 2.5, 3.5, 4.5, 2, 3], 0, 5, 5)));
  // => [0.125,0.25,0.25,0.25,0.125]
  ```

### `histogramWeighted`

- **In plain words:** Weighted histogram sums for the bin edges.

- **Call:** `m.f64.histogramWeighted(data, weights, edges)` for double precision. `m.f32.histogramWeighted(data, weights, edges)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** As `histogramCounts`; `weights` is a `Slice` of non-negative finite numbers with the length of `data`. The sums are in the unit of the weights.

- **Result:** an object with `sums` (one sum per bin) and `total`, the weight inside the edges.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `weights` or `edges`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.histogramWeighted([0.5, 1.5, 1.5, 2.5, 3.5, 4.5, 2, 3], [1, 2, 1, 2, 1, 2, 1, 2], [0, 1, 2, 3, 5])));
  // => {"sums":[1,3,3,5],"total":12}
  ```

### `histogramWeightedDensity`

- **In plain words:** Weighted histogram density for the bin edges.

- **Call:** `m.f64.histogramWeightedDensity(data, weights, edges)` for double precision. `m.f32.histogramWeightedDensity(data, weights, edges)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs and unit:** As `histogramWeighted`. The density is in 1 per unit of the data.

- **Result:** an array with one density per bin.

- **Errors:** The call throws a `StatsError` with `code` `invalid_input` or `no_value`; `input` names the argument (`data`, `weights` or `edges`.).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.histogramWeightedDensity([0.5, 1.5, 1.5, 2.5, 3.5, 4.5, 2, 3], [1, 2, 1, 2, 1, 2, 1, 2], [0, 1, 2, 3, 5])));
  // => [0.08333333333333333,0.25,0.25,0.20833333333333334]
  ```

### `fisherExact`

- **In plain words:** Check whether two categories are associated in a table of counts. Use this to compare event rates in two groups, including small groups.

- **Call:** `m.f64.fisherExact(table, alternative)` for double precision. `m.f32.fisherExact(table, alternative)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Table` | none | A 2 by 2 table of counts, in row order. | [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow. |
  | `alternative` | `number` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |

- **Result:** `TestResult`. A TestResult with unit-free sample odds ratio and p-value in [0, 1]. A zero margin gives p = 1; the ratio is infinity when only its denominator is zero and NaN when both products are zero. Fields: `statistic` (number, the test statistic) and `p_value` (number from 0 to 1, no unit).

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: The table total overflows or exceeds its permitted range. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.fisherExact([[1, 9], [11, 3]], 0)));
  // => {"statistic":0.030303030303030304,"p_value":0.0027594561852200836}
  ```

- **Method:** Sum fixed-margin table probabilities in the requested tail; the two-sided test includes probabilities at most the observed probability times (1 + 1e-7).

### `fisherConditionalOddsRatio`

- **In plain words:** Estimate how much the odds differ between two groups while keeping the table totals fixed. Use this when you need the estimate that matches a conditional table analysis.

- **Call:** `m.f64.fisherConditionalOddsRatio(table)` for double precision. `m.f32.fisherConditionalOddsRatio(table)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Table` | none | A 2 by 2 table of counts, in row order. | [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow. |

- **Result:** `number`. A unit-free odds ratio; endpoint tables give zero or infinity, and a zero margin gives NaN.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: The table total overflows or exceeds its permitted range. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.fisherConditionalOddsRatio([[1, 9], [11, 3]]));
  // => 0.037209084832381174
  ```

- **Method:** Search log odds until the conditional expected count equals the observed count.

### `fisherOddsRatioInterval`

- **In plain words:** Find bounds for the odds ratio between two groups. Use these bounds to show uncertainty in a table-based comparison.

- **Call:** `m.f64.fisherOddsRatioInterval(table, confidence, alternative)` for double precision. `m.f32.fisherOddsRatioInterval(table, confidence, alternative)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `table` | `Table` | none | A 2 by 2 table of counts, in row order. | [[a, b], [c, d]], four nonnegative u64 counts; total strictly below 2^24 for f32 or 2^53 for f64, with no u64 overflow. |
  | `confidence` | `number` | none | The confidence level of the interval. | unit-free confidence level; finite and strictly between 0 and 1. |
  | `alternative` | `number` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |

- **Result:** `Interval`. Lower and upper unit-free bounds; Less starts at zero, Greater ends at infinity, and a zero margin gives (0, infinity). Fields: `lower` (number, the lower end) and `upper` (number, the upper end), both without a unit.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: The table total overflows or exceeds its permitted range. Confidence is invalid. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.fisherOddsRatioInterval([[1, 9], [11, 3]], 0.95, 0)));
  // => {"lower":0.0006360029488751072,"upper":0.42586647569637376}
  ```

- **Method:** Invert inclusive fixed-margin probability tails by searching log odds.

### `pearson`

- **In plain words:** Measure how closely two measurements follow a straight-line relation. Use this for paired values such as temperature and length.

- **Call:** `m.f64.pearson(x, y)` for double precision. `m.f32.pearson(x, y)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |

- **Result:** `number`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.pearson([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10]));
  // => 0.9610252410055729
  ```

- **Method:** Use corrected sums of distances from the two means.

### `spearman`

- **In plain words:** Measure whether larger values of one measurement tend to go with larger values of another. Use this when the relation can bend but keeps the same direction.

- **Call:** `m.f64.spearman(x, y)` for double precision. `m.f32.spearman(x, y)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |

- **Result:** `number`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.spearman([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10]));
  // => 1
  ```

- **Method:** Compute Pearson correlation of tie-averaged ranks.

### `kendallTauB`

- **In plain words:** Measure whether pairs agree about the ordering of two measurements. Use this when ties must be included in a rank comparison.

- **Call:** `m.f64.kendallTauB(x, y)` for double precision. `m.f32.kendallTauB(x, y)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |

- **Result:** `number`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit in the rules for all functions. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.kendallTauB([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10]));
  // => 1
  ```

- **Method:** Compare every pair and adjust agreement counts for ties.

### `kendallTauBMerge`

- **In plain words:** Measure agreement in the ordering of two measurements for a larger sample. Use this when comparing every pair would take too long.

- **Call:** `m.f64.kendallTauBMerge(x, y)` for double precision. `m.f32.kendallTauBMerge(x, y)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | paired finite values, each in its own unit; equal lengths, at least two values each, under the count limit in the rules for all functions. |

- **Result:** `number`. A unit-free coefficient in [-1, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. The pair count n * (n - 1) / 2 is not below the count limit in the rules for all functions. Scratch is too short or its size overflows. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(m.f64.kendallTauBMerge([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10]));
  // => 1
  ```

- **Method:** Sort paired values and count reversed pairs with merge sorting.

### `pearsonTest`

- **In plain words:** Check for evidence of a straight-line association between two measurements. Use this when you need a p-value as well as the strength of the relation.

- **Call:** `m.f64.pearsonTest(x, y, alternative)` for double precision. `m.f32.pearsonTest(x, y, alternative)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `alternative` | `number` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |

- **Result:** `TestResult`. A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Fields: `statistic` (number, the test statistic) and `p_value` (number from 0 to 1, no unit).

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.pearsonTest([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10], 0)));
  // => {"statistic":0.9610252410055729,"p_value":0.009182345512245648}
  ```

- **Method:** Compute Pearson correlation and a Student-t tail probability with n - 2 degrees of freedom.

### `spearmanTest`

- **In plain words:** Check for evidence that two measurements tend to move in the same direction. Use this when you need a p-value for a rank-based relation.

- **Call:** `m.f64.spearmanTest(x, y, alternative)` for double precision. `m.f32.spearmanTest(x, y, alternative)` takes the same arguments and rounds the result to single precision (`f32`).

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `Slice` | unit of the data | The first sample. | paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `y` | `Slice` | unit of the data | The second sample. | paired finite values, each in its own unit; equal lengths, at least three values each, under the count limit in the rules for all functions. |
  | `alternative` | `number` | none | The direction of the check. 0 is two-sided, 1 is less, 2 is greater. | A number code. See Meaning. |

- **Result:** `TestResult`. A TestResult with a unit-free coefficient in [-1, 1] and p-value in [0, 1]. Positive means agreement, negative means opposite directions. Inputs stay unchanged. Fields: `statistic` (number, the test statistic) and `p_value` (number from 0 to 1, no unit).

- **Errors:** The call throws a `StatsError`. Its `code` is `invalid_input` or `no_value`. Cause: A rule for all functions is broken. Lengths differ, an input is constant, or the result is nonfinite. Scratch is too short or its size overflows. To correct it, read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.spearmanTest([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10], 0)));
  // => {"statistic":1,"p_value":0}
  ```

- **Method:** Compute Spearman correlation and an approximate Student-t tail probability with n - 2 degrees of freedom.

### `kolmogorovSf`

- **In plain words:** Find the tail probability of the Kolmogorov limit law.

- **Call:** `m.f64.kolmogorovSf(x)` for double precision. `m.f32.kolmogorovSf(x)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: a unit-free finite number, 0 or more. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `number`. A unit-free probability in [0, 1]; accuracy near the type epsilon.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` is negative, NaN or infinite. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kolmogorovSf(1.2)));
  // => 0.11224966667072496
  ```

- **Method:** Sum an alternating series for x of 1 or more and the equal complementary series below 1.

### `kuiperSf`

- **In plain words:** Find the tail probability of the Kuiper limit law.

- **Call:** `m.f64.kuiperSf(x)` for double precision. `m.f32.kuiperSf(x)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: a unit-free finite number, 0 or more. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `number`. A unit-free probability in [0, 1]; accuracy near the type epsilon.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` is negative, NaN or infinite. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kuiperSf(1.2)));
  // => 0.5348406352935141
  ```

- **Method:** Sum two equal series, one for x of 1 or more and one below 1.

### `kolmogorovExactSf`

- **In plain words:** Find the exact tail probability of the one-sample Kolmogorov-Smirnov statistic for n values.

- **Call:** `m.f64.kolmogorovExactSf(n, d)` for double precision. `m.f32.kolmogorovExactSf(n, d)` takes the same arguments and rounds to single precision.

- **Inputs:** `n`: the number of values, 1 or more. `d`: a unit-free statistic from 0 up; 1 or more gives 0. `scratch`: writable work space; 3 (2k - 1)^2 elements with k = floor(n d) + 1, at most `ks_one_sample_work_len(n)`. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `number`. A unit-free probability in [0, 1].

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `n` is 0, `d` is not finite or is negative, or scratch is too short. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kolmogorovExactSf(5, 0.4)));
  // => 0.30879999999999974
  ```

- **Method:** Raise a matrix of size 2k - 1 to the power n by repeated squaring with power-of-2 rescaling.

### `ksOneSample`

- **In plain words:** Test one sample against a fixed model with the Kolmogorov-Smirnov test.

- **Call:** `m.f64.ksOneSample(cdfValues, method)` for double precision. `m.f32.ksOneSample(cdfValues, method)` takes the same arguments and rounds to single precision.

- **Inputs:** `cdf_values`: model distribution function values from 0 to 1 (unit-free), any order; sorted in place. `method`: `Exact` or `Asymptotic`. `scratch`: writable work space, used by `Exact` only; see `ks_one_sample_work_len`. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `TestResult`. A `TestResult`: unit-free D and a p-value in [0, 1].

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A value is outside 0 to 1 or not finite, the slice is empty, or scratch is too short. The exact p-value has a small absolute error. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.ksOneSample([0.1, 0.35, 0.4, 0.8, 0.95], 1)));
  // => {"statistic":0.20000000000000007,"p_value":0.9882610776435244}
  ```

- **Method:** Find D+ and D-, then use the limit law or the exact matrix power.

### `ksTwoSample`

- **In plain words:** Test whether two independent samples come from the same distribution with the Kolmogorov-Smirnov test.

- **Call:** `m.f64.ksTwoSample(x, y, method)` for double precision. `m.f32.ksTwoSample(x, y, method)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`, `y`: nonempty finite samples in the same unit. `method`: `Exact` or `Asymptotic`. `scratch`: m + n elements; `Exact` also n + 1. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `TestResult`. A `TestResult`: unit-free D and a p-value in [0, 1]. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A data rule is broken or scratch is too short. `Exact` rejects pooled ties and C(m + n, m) above 2^(precision bits - 2). Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.ksTwoSample([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10], 0)));
  // => {"statistic":0.2,"p_value":1}
  ```

- **Method:** Walk the pooled order and compare counts; the exact method counts the paths that stay inside the band.

### `kuiperOneSample`

- **In plain words:** Test one sample against a fixed model with the Kuiper test.

- **Call:** `m.f64.kuiperOneSample(cdfValues)` for double precision. `m.f32.kuiperOneSample(cdfValues)` takes the same arguments and rounds to single precision.

- **Inputs:** `cdf_values`: model distribution function values from 0 to 1 (unit-free); sorted in place. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `TestResult`. A `TestResult`: unit-free V and a p-value in [0, 1].

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. The slice is empty or has a value outside 0 to 1. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kuiperOneSample([0.1, 0.35, 0.4, 0.8, 0.95])));
  // => {"statistic":0.4,"p_value":0.9275884224931559}
  ```

- **Method:** Find D+ and D-, add them and use the Kuiper limit law.

### `kuiperTwoSample`

- **In plain words:** Test whether two independent samples come from the same distribution with the Kuiper test.

- **Call:** `m.f64.kuiperTwoSample(x, y)` for double precision. `m.f32.kuiperTwoSample(x, y)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`, `y`: nonempty finite samples in the same unit.  A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `TestResult`. A `TestResult`: unit-free V and a p-value in [0, 1]. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A data rule is broken or scratch is too short. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kuiperTwoSample([1.25, 2.5, 4.75, 8.125, 9], [1, 3, 6, 7, 10])));
  // => {"statistic":0.4,"p_value":0.9995710503872137}
  ```

- **Method:** Walk the pooled order in exact whole numbers and use the Kuiper limit law.

### `andersonDarlingSf`

- **In plain words:** Find the tail probability of the limit law of the Anderson-Darling statistic.

- **Call:** `m.f64.andersonDarlingSf(x, copies)` for double precision. `m.f32.andersonDarlingSf(x, copies)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: a unit-free finite number; 0 or less gives 1, above 700 gives 0. `copies`: a whole number from 1 to 1000. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `number`. A unit-free probability in [0, 1]; the checks in `tests/ecdf_tests.rs` agree with an independent mpmath integral to 1e-8.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` is NaN or infinite, or `copies` is outside 1 to 1000. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.andersonDarlingSf(2, 1)));
  // => 0.09183677494125173
  ```

- **Method:** Integrate Re[exp(-s x) M(s)/s] along s = c + i y with a continuous phase for odd copies.

### `andersonDarlingSfAt`

- **In plain words:** Find the Anderson-Darling tail probability with a chosen contour position.

- **Call:** `m.f64.andersonDarlingSfAt(x, copies, c)` for double precision. `m.f32.andersonDarlingSfAt(x, copies, c)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: above 0 and at most 700. `copies`: from 1 to 1000. `c`: above 0 and below 1. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `number`. A unit-free number near a probability (not clamped).

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. An argument is outside its range. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.andersonDarlingSfAt(2, 1, 0.7)));
  // => 0.09183677494125211
  ```

- **Method:** Same as `anderson_darling_sf`.

### `andersonDarlingOneSample`

- **In plain words:** Test one sample against a fixed model with the Anderson-Darling test.

- **Call:** `m.f64.andersonDarlingOneSample(cdfValues)` for double precision. `m.f32.andersonDarlingOneSample(cdfValues)` takes the same arguments and rounds to single precision.

- **Inputs:** `cdf_values`: model distribution function values above 0 and below 1 (unit-free); sorted in place. A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `TestResult`. A `TestResult`: unit-free A2 and a limit-law p-value in [0, 1].

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. The slice is empty or has a value that is not above 0 and below 1. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.andersonDarlingOneSample([0.1, 0.35, 0.4, 0.8, 0.95])));
  // => {"statistic":0.2798097635604275,"p_value":0.952507436481334}
  ```

- **Method:** Sum logarithms of the sorted values and use the limit law with copies = 1.

### `andersonDarlingKSample`

- **In plain words:** Test whether k samples come from the same distribution with the Anderson-Darling test.

- **Call:** `m.f64.andersonDarlingKSample(data, sizes)` for double precision. `m.f32.andersonDarlingKSample(data, sizes)` takes the same arguments and rounds to single precision.

- **Inputs:** `data`: the samples one after the other, finite, in the same unit. `sizes`: the length of each sample, k of 2 or more, each 1 or more, adding up to the length of `data`, at least 4.  A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `AdKSampleResult`. An `AdKSampleResult` with unit-free `statistic`, `mean`, `variance` and `p_value`. Inputs stay unchanged.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A data rule is broken, `sizes` is wrong or scratch is too short. `NoValue` means all values are equal. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.andersonDarlingKSample([1.25, 2.5, 4.75, 8.125, 9].concat([1, 3, 6, 7, 10]), [5, 5])));
  // => {"statistic":0.3574603174603175,"mean":1,"variance":0.40686121009250314,"p_value":0.9786413566344602}
  ```

- **Method:** Compare each sample count with the pooled count at every distinct value.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `kaplanMeier`

- **In plain words:** Estimate how the values of a set with limits are spread, when some values are only known to be above or below a limit. Use this for survival times, detection limits and similar data.

- **Call:** `m.f64.kaplanMeier(values, detected, censoring)` for double precision. `m.f32.kaplanMeier(values, detected, censoring)` takes the same arguments and rounds to single precision.

- **Inputs:** `values`: nonempty finite values; each limit is given by its value (unit U). `detected`: `true` for a measured value, `false` for a limit; same length as `values` (unit-free). `censoring`: `Right`: each limit is a lower limit; `Left`: each limit is an upper limit (unit-free). `order`: work space; at least as long as `values` (unit-free). `out_values`: receives the distinct measured values in increasing order; room for each of them (unit U). `out_cdf`: receives the estimate of P(X <= y) at each of them, in [0, 1] (unit-free). `out_variance`: receives the variance of that estimate (unit-free). A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `KaplanMeier`. A `KaplanMeier`: `steps` (the count of distinct measured values), `below_first` (the estimate of P(X < first value): 0 for `Right`) and its variance. `values` and `detected` stay unchanged.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A common data rule is broken, `detected` has another length than `values`, `order` or an output is too short, or no value is measured. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kaplanMeier([1.25, 2.5, 4.75, 8.125, 9], [1, 1, 0, 1, 1], 0)));
  // => {"steps":4,"below_first":0,"below_first_variance":0,"values":[1.25,2.5,8.125,9],"cdf":[0.19999999999999996,0.3999999999999999,0.7,1],"variance":[0.03200000000000001,0.048000000000000015,0.057000000000000016,0]}
  ```

- **Method:** Take the risk set at each measured value, then the product of 1 - d/n and the sum of d/(n (n - d)). `Left` is the reflection of the `Right` case.

### `kaplanMeierAt`

- **In plain words:** Read the estimated share of the population at or below a point from the result of `kaplan_meier`.

- **Call:** `m.f64.kaplanMeierAt(t, stepsValues, stepsCdf, belowFirst)` for double precision. `m.f32.kaplanMeierAt(t, stepsValues, stepsCdf, belowFirst)` takes the same arguments and rounds to single precision.

- **Inputs:** `t`: a finite point (unit U). `steps_values`: the increasing measured values from `kaplan_meier`, at least one (unit U). `steps_cdf`: the estimates at them; same length (unit-free). `below_first`: the estimate below the first value; finite (unit-free). A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `number`. The estimate at `t`, a unit-free number in [0, 1].

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `t` is not finite, a slice is empty or not finite, the two slices differ in length, or `below_first` is not finite. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kaplanMeierAt(2.5, [1, 2, 3], [0.2, 0.5, 0.9], 0)));
  // => 0.5
  ```

- **Method:** Find the last step at or below `t` by a binary search.

### `kaplanMeierQuantile`

- **In plain words:** Find the smallest measured value below which a chosen share of the population lies, from the result of `kaplan_meier`. Use 0.5 for the median.

- **Call:** `m.f64.kaplanMeierQuantile(p, stepsValues, stepsCdf, belowFirst)` for double precision. `m.f32.kaplanMeierQuantile(p, stepsValues, stepsCdf, belowFirst)` takes the same arguments and rounds to single precision.

- **Inputs:** `p`: above 0 and below 1 (unit-free). `steps_values`: as for `kaplan_meier_at` (unit U). `steps_cdf`: as for `kaplan_meier_at` (unit-free). `below_first`: as for `kaplan_meier_at` (unit-free). A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `number`. A value of the data in unit U.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `p` is outside (0, 1), an input is not valid, `p` is at or below `below_first`, or no estimate reaches `p`. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kaplanMeierQuantile(0.4, [1, 2, 3], [0.2, 0.5, 0.9], 0)));
  // => 2
  ```

- **Method:** Take the first step whose estimate is at least `p`.

### `kaplanMeierMean`

- **In plain words:** Estimate the mean of a set of values with limits, with its variance. The mean is a bound when the largest values are limits.

- **Call:** `m.f64.kaplanMeierMean(values, detected, censoring)` for double precision. `m.f32.kaplanMeierMean(values, detected, censoring)` takes the same arguments and rounds to single precision.

- **Inputs:** `values`: as for `kaplan_meier` (unit U). `detected`: as for `kaplan_meier` (unit-free). `censoring`: as for `kaplan_meier` (unit-free). `order`: work space; at least as long as `values` (unit-free). A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `KaplanMeierMean`. A `KaplanMeierMean`: `mean` in unit U, `variance` in unit U squared and `restricted`.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A common data rule is broken, `detected` has another length, `order` is too short, no value is measured, or a result is not finite. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kaplanMeierMean([1.25, 2.5, 4.75, 8.125, 9], [1, 1, 0, 1, 1], 0)));
  // => {"mean":5.8875,"variance":2.2123906250000003,"restricted":false}
  ```

- **Method:** Sum the survival estimate times the width of each step from the first measured value to the largest value, and the squared tail sums times the Greenwood terms for the variance.

### `kaplanMeierInterval`

- **In plain words:** Give a confidence interval for the estimated share at one point that always stays between 0 and 1.

- **Call:** `m.f64.kaplanMeierInterval(cdf, variance, censoring, level)` for double precision. `m.f32.kaplanMeierInterval(cdf, variance, censoring, level)` takes the same arguments and rounds to single precision.

- **Inputs:** `cdf`: one estimate, in [0, 1] (unit-free). `variance`: its variance, finite and not negative (unit-free). `censoring`: the kind of limits of the data (unit-free). `level`: above 0 and below 1; no default (unit-free). A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `CensoredInterval`. A `CensoredInterval` with `low` and `high`, unit-free numbers with 0 < low < cdf < high < 1 when the variance is positive.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `cdf` is outside [0, 1], `variance` is negative or not finite, `level` is outside (0, 1), or the product estimate is 0 or 1. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kaplanMeierInterval(0.4, 0.02, 0, 0.9)));
  // => {"low":0.21269913356802972,"high":0.6641698773276805}
  ```

- **Method:** Compute u = z sqrt(variance) / (P |ln P|) and the ends P^exp(u) and P^exp(-u).

### `logrankTest`

- **In plain words:** Check whether two groups with limits differ in how their values are spread. Use this to compare survival times or measurements with detection limits.

- **Call:** `m.f64.logrankTest(x, xDetected, y, yDetected, censoring, weight, alternative)` for double precision. `m.f32.logrankTest(x, xDetected, y, yDetected, censoring, weight, alternative)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: nonempty finite first sample (unit U). `x_detected`: flags of `x`; same length (unit-free). `y`: nonempty finite second sample (unit U). `y_detected`: flags of `y`; same length (unit-free). `censoring`: the kind of limits of both samples (unit-free). `weight`: `Logrank` or `Gehan` (unit-free). `alternative`: `TwoSided`, `Less` or `Greater` (unit-free). `order`: work space; at least the two lengths together (unit-free). A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `LogrankResult`. A `LogrankResult`: `score`, `variance`, `statistic` (positive when the first sample has larger values) and `p_value` in [0, 1].

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A common data rule is broken, a flag slice has another length, `order` is too short, no value is measured, or the variance is zero. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.logrankTest([1.25, 2.5, 4.75, 8.125, 9], [1, 1, 0, 1, 1], [1, 3, 6, 7, 10], [1, 0, 1, 1, 1], 0, 0, 0)));
  // => {"score":0.37777777777777777,"variance":1.7091358024691359,"statistic":-0.288966915182209,"p_value":0.7726066958553212}
  ```

- **Method:** Sum the weighted differences and the hypergeometric variances over the measured values of the pooled data, then use the normal tail.

### `generalizedKendall`

- **In plain words:** Measure how two paired variables move together when some values are limits. Use this when one or both variables have detection limits.

- **Call:** `m.f64.generalizedKendall(x, xDetected, xCensoring, y, yDetected, yCensoring, alternative)` for double precision. `m.f32.generalizedKendall(x, xDetected, xCensoring, y, yDetected, yCensoring, alternative)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: at least three finite values (unit U). `x_detected`: flags of `x`; same length (unit-free). `x_censoring`: the kind of limits of `x` (unit-free). `y`: as many finite values as `x` (unit V). `y_detected`: flags of `y` (unit-free). `y_censoring`: the kind of limits of `y` (unit-free). `alternative`: `TwoSided`, `Less` or `Greater` (unit-free). A slice is a number array or a typed array. A `detected` list holds `true`, `false`, 1 or 0, one for each value. The code of `method` is 0 for exact and 1 for asymptotic. The code of `censoring` is 0 for right and 1 for left. The code of `weight` is 0 for log-rank and 1 for Gehan. The code of `alternative` is 0 for two-sided, 1 for less and 2 for greater.

- **Result:** `CensoredKendall`. A `CensoredKendall`: `tau` in [-1, 1], `score`, `variance`, `statistic` and `p_value` in [0, 1].

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A common data rule is broken, the lengths differ, fewer than three pairs are given, no order is known in one variable, or the variance is zero. Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.generalizedKendall([1.25, 2.5, 4.75, 8.125, 9], [1, 1, 0, 1, 1], 0, [1, 3, 6, 7, 10], [1, 0, 1, 1, 1], 0, 0)));
  // => {"tau":0.6681531047810609,"score":10,"variance":39.2,"statistic":1.5971914124998499,"p_value":0.11022304635486532}
  ```

- **Method:** Sum the products of the pair orders over all ordered pairs, with the exact variance over all pairings and the normal tail. Time N squared, no work memory.

### `ratioOfMeans`

- **In plain words:** Find the limits of the ratio of two sample means from raw samples. Use this when you want a confidence set for mean(x) / mean(y).

- **Call:** `m.f64.ratioOfMeans(x, y, variances, confidence)` for double precision. `m.f32.ratioOfMeans(x, y, variances, confidence)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: at least two finite values (unit U). `y`: at least two finite values (unit V). `variances`: `"pooled"` or `"welch"` (unit-free). `confidence`: between 0 and 1 (unit-free).

- **Result:** `RatioOfMeansResult`: `ratio`, `df`, `t_quantile`, `kind` and `status` (the same name: `bounded`, `outside`, `at_most`, `at_least` or `unlimited`), then `lower`, `upper`, `up_to` and `from`. A limit that does not exist is `null`, never a number; `has_lower` and `has_upper` tell which limits exist.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. The mean of `y` is zero, a value is not finite, a count is too small or `confidence` is outside (0, 1). Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.ratioOfMeans([12, 13.5, 11.8, 12.9, 13.1], [6.1, 5.8, 6.4, 6, 5.7], "pooled", 0.95)));
  // => {"ratio":2.11,"df":8,"t_quantile":2.3060041352041667,"kind":"bounded","status":"bounded","lower":1.906019969514653,"upper":2.3522230064664638,"up_to":null,"from":null,"has_lower":true,"has_upper":true}
  ```

- **Method:** Fieller set: the ratios that a t test does not refuse, from the roots of a quadratic in the ratio. Time N, no work memory.

### `ratioOfMeansFromSummary`

- **In plain words:** Find the limits of the ratio of two means from summary numbers. Use this when you have the means, the standard deviations and the counts, not the samples.

- **Call:** `m.f64.ratioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)` for double precision. `m.f32.ratioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)` takes the same arguments and rounds to single precision.

- **Inputs:** `mean1`, `mean2`: finite (unit U and V). `sd1`, `sd2`: finite, 0 or more. `n1`, `n2`: counts, at least 2. `variances`: `"pooled"` or `"welch"`. `confidence`: between 0 and 1 (unit-free).

- **Result:** `RatioOfMeansResult`: `ratio`, `df`, `t_quantile`, `kind` and `status` (the same name: `bounded`, `outside`, `at_most`, `at_least` or `unlimited`), then `lower`, `upper`, `up_to` and `from`. A limit that does not exist is `null`, never a number; `has_lower` and `has_upper` tell which limits exist.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. The mean of `y` is zero, a value is not finite, a count is too small or `confidence` is outside (0, 1). Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.ratioOfMeansFromSummary(12.5, 0.7, 5, 6, 0.3, 5, "welch", 0.95)));
  // => {"ratio":2.0833333333333335,"df":7.899407230416171,"t_quantile":2.311125548651658,"kind":"bounded","status":"bounded","lower":1.9269470530820765,"upper":2.2508771224379345,"up_to":null,"from":null,"has_lower":true,"has_upper":true}
  ```

- **Method:** Fieller set: the ratios that a t test does not refuse, from the roots of a quadratic in the ratio. Time N, no work memory.

### `ratioOfMeansPaired`

- **In plain words:** Find the limits of the ratio of two means for paired samples. Use this when each x has one y.

- **Call:** `m.f64.ratioOfMeansPaired(x, y, confidence)` for double precision. `m.f32.ratioOfMeansPaired(x, y, confidence)` takes the same arguments and rounds to single precision.

- **Inputs:** `x`: at least two finite values (unit U). `y`: as many finite values as `x` (unit V). `confidence`: between 0 and 1 (unit-free).

- **Result:** `RatioOfMeansResult`: `ratio`, `df`, `t_quantile`, `kind` and `status` (the same name: `bounded`, `outside`, `at_most`, `at_least` or `unlimited`), then `lower`, `upper`, `up_to` and `from`. A limit that does not exist is `null`, never a number; `has_lower` and `has_upper` tell which limits exist.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. The mean of `y` is zero, a value is not finite, a count is too small or `confidence` is outside (0, 1). Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.ratioOfMeansPaired([10, 12, 9.5, 11, 10.5, 12.5], [5.2, 6.1, 4.6, 5.8, 5.1, 6.4], 0.95)));
  // => {"ratio":1.97289156626506,"df":5,"t_quantile":2.5705818356363146,"kind":"bounded","status":"bounded","lower":1.9090370432373356,"upper":2.047679986314488,"up_to":null,"from":null,"has_lower":true,"has_upper":true}
  ```

- **Method:** Fieller set: the ratios that a t test does not refuse, from the roots of a quadratic in the ratio. Time N, no work memory.

### `describeSample`

- **In plain words:** Describe one sample in one record: count, mean, spread, interval of the mean, quartiles and shape. A measured input needs no other form: the record has the standard error and the intervals.

- **Call:** `m.f64.describeSample(data, confidence)` for double precision. `m.f32.describeSample(data, confidence)` takes the same arguments and rounds to single precision.

- **Inputs:** `data`: at least two finite values (unit U). `confidence`: between 0 and 1 (unit-free).

- **Result:** `SampleSummary`: `count`, `mean`, `variance`, `std_dev`, `std_error`, `mean_low`, `mean_high`, `smallest`, `q1`, `median`, `q3`, `largest`, `iqr`, `skewness` and `kurtosis`. Unit U, except `count`, `skewness` and `kurtosis` (none) and `variance` (U squared). An absent `skewness` or `kurtosis` is `null`.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` when a rule is broken. `data` has fewer than 2 values or a value that is not finite (name `data`), or `confidence` is outside (0, 1) (name `confidence`). Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.describeSample([2, 4, 4, 4, 5, 5, 7, 9], 0.95)));
  // => {"count":8,"mean":5,"variance":4.571428571428571,"std_dev":2.138089935299395,"std_error":0.7559289460184544,"mean_low":3.2125120817637898,"mean_high":6.78748791823621,"smallest":2,"q1":4,"median":4.5,"q3":5.5,"largest":9,"iqr":1.5,"skewness":0.8184875533567997,"kurtosis":0.940625}
  ```

- **Method:** Moments, the t interval of the mean, quartiles of type 7 and the standard shape measures. Time N log N; the module allocates the sorted copy.

### `compareTwoGroups`

- **In plain words:** Compare two independent groups in one record: the Welch test, the interval of the difference and the effect sizes. A measured input needs no other form: the record has the standard error and the intervals.

- **Call:** `m.f64.compareTwoGroups(x, y, confidence)` for double precision. `m.f32.compareTwoGroups(x, y, confidence)` takes the same arguments and rounds to single precision.

- **Inputs:** `x` and `y`: at least two finite values each (unit U). `confidence`: between 0 and 1 (unit-free).

- **Result:** `GroupComparison`: `count_x`, `count_y`, `mean_x`, `mean_y`, `difference` (x minus y), `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `cohen_d`, `hedges_g`, `g_low` and `g_high`. Unit U for the means and the difference; the rest has none.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` when a rule is broken. A group has fewer than 2 values or a value that is not finite (name `x` or `y`), or `confidence` is outside (0, 1). Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.compareTwoGroups([5.1, 4.9, 5.6, 5.8, 6.0], [4.2, 4.4, 4.8, 4.1, 4.6, 4.5], 0.95)));
  // => {"count_x":5,"count_y":6,"mean_x":5.4799999999999995,"mean_y":4.433333333333334,"difference":1.046666666666666,"t":4.482970449621655,"df":5.995910028600902,"p_two_sided":0.004186114758962022,"difference_low":0.475276639536823,"difference_high":1.6180566937965088,"cohen_d":2.8648235908057735,"hedges_g":2.6192672830224213,"g_low":1.004810848006253,"g_high":4.23372371803859}
  ```

- **Method:** Welch t test, Cohen d, Hedges g and a large-sample interval of g. Time N.

### `comparePaired`

- **In plain words:** Compare paired values (before and after) in one record: the mean change, the t test, the interval and the effect size dz. A measured input needs no other form: the record has the standard error and the intervals.

- **Call:** `m.f64.comparePaired(before, after, confidence)` for double precision. `m.f32.comparePaired(before, after, confidence)` takes the same arguments and rounds to single precision.

- **Inputs:** `before`: at least two finite values (unit U). `after`: as many finite values as `before`. `confidence`: between 0 and 1 (unit-free).

- **Result:** `PairedComparison`: `count`, `mean_difference` (after minus before), `sd_difference`, `t`, `df`, `p_two_sided`, `difference_low`, `difference_high`, `effect_dz`, `dz_low` and `dz_high`. Unit U for the mean and the spread of the changes; the rest has none.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` when a rule is broken. A list has fewer than 2 values or a value that is not finite, the lists differ in length (name `after`), or `confidence` is outside (0, 1). Read `e.input` and `e.reason`, then change that input.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.comparePaired([120, 132, 128, 141, 135], [115, 128, 127, 133, 130], 0.95)));
  // => {"count":5,"mean_difference":-4.6,"sd_difference":2.5099800796022267,"t":-4.09800570932384,"df":4,"p_two_sided":0.0148772915627785,"difference_low":-7.716551901050703,"difference_high":-1.4834480989492964,"effect_dz":-1.8326838676460702,"dz_low":-3.2674431239665718,"dz_high":-0.39792461132556856}
  ```

- **Method:** Paired t test of the changes and the effect size dz. Time N.

### `tTestOneSample`

- **In plain words:** Check whether the average of one group of measurements differs from a value that you expected. Use this to compare a batch against a target, and read the interval for the size of the gap.

- **Call:** `m.f64.tTestOneSample(x, mu0, confidence)` for double precision. `m.f32.tTestOneSample(x, mu0, confidence)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `x`: finite measurements, at least 2, under the common count limit. - `mu0`: the mean that the null hypothesis states; finite. - `confidence`: the level of the interval: finite, above 0 and below 1.

- **Result:** `TTestResult`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` has fewer than 2 values or a value that is not finite (name `x`). `mu0` is not finite (name `mu0`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All values of `x` are equal, so the statistic is not defined (`NoValue`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.tTestOneSample([4.8, 5.1, 5.3, 4.9, 5.2, 5.0], 5, 0.95)));
  // => {"statistic":0.654653670707975,"df":5,"p_two_sided":0.5416045607931215,"p_less":0.7291977196034393,"p_greater":0.27080228039656074,"estimate":5.05,"standard_error":0.07637626158259732,"ci_low":4.853668569301967,"ci_high":5.246331430698032}
  ```

- **Method:** t = (mean - mu0) / (s / sqrt(n)) with s the sample standard deviation (divisor n - 1) and df = n - 1. The p-values come from the Student t distribution; the interval is the mean plus and minus the t quantile at (1 + confidence) / 2 times s / sqrt(n).

### `tTestTwoSample`

- **In plain words:** Check whether the averages of two independent groups differ. Use this to compare two batches, and read the interval for the size of the difference.

- **Call:** `m.f64.tTestTwoSample(x, y, variances, confidence)` for double precision. `m.f32.tTestTwoSample(x, y, variances, confidence)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `x`: finite values of the first group, at least 2. - `y`: finite values of the second group, at least 2. - `variances`: `Pooled` for equal variances, `Welch` for unequal variances. - `confidence`: the level of the interval: finite, above 0 and below 1.

- **Result:** `TTestResult`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is mean(x) - mean(y). `df` is a float; the Welch value is not a whole number in general.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both groups have zero variance, so the statistic is not defined (`NoValue`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.tTestTwoSample([4.8, 5.1, 5.3, 4.9, 5.2, 5.0], [5.6, 5.9, 5.4, 6.1, 5.8, 6.0], "welch", 0.95)));
  // => {"statistic":-5.724245827291326,"df":9.069071636177126,"p_two_sided":0.00027735882826459527,"p_less":0.00013867941413229763,"p_greater":0.9998613205858677,"estimate":-0.75,"standard_error":0.13102162671355694,"ci_low":-1.0460477646863977,"ci_high":-0.45395223531360224}
  ```

- **Method:** Welch: t = (m1 - m2) / sqrt(s1^2/n1 + s2^2/n2) with the Welch-Satterthwaite degrees of freedom. Pooled: sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2) / (n1 + n2 - 2), t = (m1 - m2) / (sp sqrt(1/n1 + 1/n2)), df = n1 + n2 - 2. Source: NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.3.

### `tTestPaired`

- **In plain words:** Check whether paired measurements changed on average, for example before and after a treatment on the same samples. Use this when each value of one list belongs to the same item as the value of the other list.

- **Call:** `m.f64.tTestPaired(x, y, confidence)` for double precision. `m.f32.tTestPaired(x, y, confidence)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `x`: finite values, at least 2. - `y`: finite values with the length of `x`. - `confidence`: the level of the interval: finite, above 0 and below 1.

- **Result:** `TTestResult`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data. The estimate is the mean of x_i - y_i.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). `y` has another length than `x` (name `y`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). All differences are equal (`NoValue`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.tTestPaired([5.6, 5.9, 5.4, 6.1, 5.8, 6.0], [4.8, 5.1, 5.3, 4.9, 5.2, 5.0], 0.95)));
  // => {"statistic":4.858127067234722,"df":5,"p_two_sided":0.004640739110578168,"p_less":0.9976796304447109,"p_greater":0.002320369555289084,"estimate":0.75,"standard_error":0.154380482358792,"ci_low":0.35315233627171677,"ci_high":1.1468476637282832}
  ```

- **Method:** The one-sample test of the differences x_i - y_i against 0.

### `tTestOneSampleFromSummary`

- **In plain words:** Run the one-sample t test when you only have the mean, the standard deviation and the count, as a paper often gives them.

- **Call:** `m.f64.tTestOneSampleFromSummary(mean, sd, n, mu0, confidence)` for double precision. `m.f32.tTestOneSampleFromSummary(mean, sd, n, mu0, confidence)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `mean`: the sample mean; finite. - `sd`: the sample standard deviation with divisor n - 1; finite, not negative. - `n`: the count, at least 2. - `mu0`: the mean that the null hypothesis states; finite. - `confidence`: the level of the interval: finite, above 0 and below 1.

- **Result:** `TTestResult`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `mean`, `sd` or `mu0` is not finite, or `sd` is negative (names `mean`, `sd`, `mu0`). `n` is below 2 (name `n`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). `sd` is 0 (`NoValue`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.tTestOneSampleFromSummary(5.08, 0.19, 6, 5, 0.95)));
  // => {"statistic":1.031364102224497,"df":5,"p_two_sided":0.34965266490251523,"p_less":0.8251736675487424,"p_greater":0.17482633245125762,"estimate":5.08,"standard_error":0.07756717518813397,"ci_low":4.8806072284197635,"ci_high":5.279392771580237}
  ```

- **Method:** The formulas of `t_test_one_sample` with the given mean, standard deviation and count.

### `tTestTwoSampleFromSummary`

- **In plain words:** Run the two-sample t test when you only have the mean, the standard deviation and the count of each group, as a paper often gives them.

- **Call:** `m.f64.tTestTwoSampleFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)` for double precision. `m.f32.tTestTwoSampleFromSummary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `mean1`: mean of the first group; finite. - `sd1`: standard deviation (divisor n - 1) of the first group; finite, not negative. - `n1`: count of the first group, at least 2. - `mean2`: mean of the second group; finite. - `sd2`: standard deviation of the second group; finite, not negative. - `n2`: count of the second group, at least 2. - `variances`: `Pooled` or `Welch`. - `confidence`: the level of the interval: finite, above 0 and below 1.

- **Result:** `TTestResult`. A `TTestResult`: unit-free `statistic`, `df` and the three p-values (each in [0, 1]) `p_two_sided`, `p_less`, `p_greater`; `estimate`, `standard_error`, `ci_low` and `ci_high` in the unit U of the data.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A mean or a standard deviation is not finite, or a standard deviation is negative (names `mean1`, `sd1`, `mean2`, `sd2`). A count is below 2 (names `n1`, `n2`). `confidence` is outside (0, 1) or not finite (`InvalidInput`, name `confidence`). Both standard deviations are 0 (`NoValue`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.tTestTwoSampleFromSummary(5.08, 0.19, 6, 5.8, 0.25, 6, "pooled", 0.95)));
  // => {"statistic":-5.6165504489173115,"df":10,"p_two_sided":0.00022251979486235052,"p_less":0.00011125989743117526,"p_greater":0.9998887401025688,"estimate":-0.7199999999999998,"standard_error":0.12819256348686273,"ci_low":-1.0056308312407956,"ci_high":-0.4343691687592039}
  ```

- **Method:** The formulas of `t_test_two_sample` with the given summary numbers.

### `cohenD`

- **In plain words:** Measure how big the difference between two groups is, in units of their spread. Use this next to a p-value, which does not say how large an effect is.

- **Call:** `m.f64.cohenD(x, y)` for double precision. `m.f32.cohenD(x, y)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `x`: finite values of the first group, at least 2. - `y`: finite values of the second group, at least 2.

- **Result:** `number`. Cohen's d, unit-free: (mean(x) - mean(y)) / sp with the pooled standard deviation sp. This is a definition in common use; it was not read from a source.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.cohenD([4.8, 5.1, 5.3, 4.9, 5.2, 5.0], [5.6, 5.9, 5.4, 6.1, 5.8, 6.0])));
  // => -3.3048948692942393
  ```

- **Method:** (m1 - m2) / sp with sp^2 = ((n1 - 1) s1^2 + (n2 - 1) s2^2) / (n1 + n2 - 2).

### `hedgesG`

- **In plain words:** Measure the size of the difference between two groups in units of their spread, with a small-sample correction. Use this instead of Cohen's d when the groups are small.

- **Call:** `m.f64.hedgesG(x, y)` for double precision. `m.f32.hedgesG(x, y)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `x`: finite values of the first group, at least 2. - `y`: finite values of the second group, at least 2.

- **Result:** `number`. Hedges' g, unit-free: `cohen_d` times (1 - 3 / (4 (n1 + n2) - 9)). This is a definition in common use; it was not read from a source.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `x` or `y` has fewer than 2 values or a value that is not finite (names `x`, `y`). Both groups have zero variance (`NoValue`).

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.hedgesG([4.8, 5.1, 5.3, 4.9, 5.2, 5.0], [5.6, 5.9, 5.4, 6.1, 5.8, 6.0])));
  // => -3.050672187040836
  ```

- **Method:** cohen_d * (1 - 3 / (4 (n1 + n2) - 9)).

### `anovaOneWay`

- **In plain words:** Check whether three or more groups share the same average. Use this after a two-group comparison when you have more groups.

- **Call:** `m.f64.anovaOneWay(groups)` for double precision. `m.f32.anovaOneWay(groups)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `groups`: a slice of k slices; unit U; k at least 2, each group at least one finite value, and the total count N above k.

- **Result:** `AnovaResult`. An `AnovaResult`: `ss_between`, `ss_within` and `ss_total` in U squared; `df_between` = k - 1 and `df_within` = N - k; `ms_between`, `ms_within`, `f`, `p_value` in [0, 1], `eta_squared` and `omega_squared`, all unit-free except the sums and mean squares. When the within variance is zero and the means differ, `f` is infinity and `p_value` is 0. Inputs stay unchanged. The p-value is computed in `f64`.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A group count below 2, an empty group, a value that is not finite, or N not above k gives an input error named `groups`. All values equal gives a no-value error.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.anovaOneWay([[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]])));
  // => {"ss_between":27.897333333333336,"ss_within":17.452,"ss_total":45.349333333333334,"df_between":2,"df_within":12,"ms_between":13.948666666666668,"ms_within":1.4543333333333335,"f":9.591107036442814,"p_value":0.0032482226008592996,"eta_squared":0.6151652357991297,"omega_squared":0.5339040388573545}
  ```

- **Method:** Shift the data by one of their values, sum the mean-centred squares in two passes, and take the upper F tail.

### `anovaOneWayFromSummary`

- **In plain words:** Check whether three or more groups share the same average when you only have each group's count, average and spread. Use this when the raw measurements are not at hand.

- **Call:** `m.f64.anovaOneWayFromSummary(n, mean, sd)` for double precision. `m.f32.anovaOneWayFromSummary(n, mean, sd)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `n`: group counts, at least 2 groups, each at least 1, total above k. - `mean`: group averages in U, finite, one for each group. - `sd`: group sample standard deviations in U, finite and at least 0, one for each group.

- **Result:** `AnovaResult`. An `AnovaResult`, as for `anova_one_way`.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. `n` has fewer than 2 groups, a zero count, or a total not above k; `mean` or `sd` differ in length from `n`, are not finite, or `sd` is negative. All values equal gives a no-value error.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.anovaOneWayFromSummary([5, 5, 5], [5.34, 7.68, 8.56], [1.0, 1.1, 1.5])));
  // => {"ss_between":27.69733333333334,"ss_within":17.84,"ss_total":45.537333333333336,"df_between":2,"df_within":12,"ms_between":13.84866666666667,"ms_within":1.4866666666666666,"f":9.315246636771302,"p_value":0.0036154597568732647,"eta_squared":0.6082335373173661,"omega_squared":0.5257740728138824}
  ```

- **Method:** Combine the weighted averages for the grand mean, then sum the between and within squares from the summaries.

### `kruskalWallis`

- **In plain words:** Check whether three or more groups tend to have larger or smaller values than each other, using ranks. Use this when the groups are not bell-shaped or the data are ordered.

- **Call:** `m.f64.kruskalWallis(groups)` for double precision. `m.f32.kruskalWallis(groups)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `groups`: a slice of k slices; unit U; k at least 2, each group at least one finite value. - `scratch`: writable work space, at least 2 N elements of U, where N is the total count. - `order`: writable index storage, at least N elements.

- **Result:** `KruskalWallisResult`. A `KruskalWallisResult`: unit-free `h`, `df` = k - 1, `p_value` in [0, 1] and `tie_correction` (1 without ties). Inputs stay unchanged.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. A group count below 2, an empty group, or a value that is not finite gives an input error named `groups`; a short `scratch` or `order` gives an input error with that name. All values equal gives a no-value error.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.kruskalWallis([[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]])));
  // => {"h":8.389982110912344,"df":2,"p_value":0.01507087726360844,"tie_correction":0.9982142857142857}
  ```

- **Method:** Rank all values with mid-ranks, compare each group's mean rank with (N + 1) / 2, divide by the rank spread, and take the upper chi-square tail.

### `fTestVariances`

- **In plain words:** Compare the spread of two samples with the F test. Use it when you want to know whether two groups have the same variance; it is sensitive to data that are not bell-shaped.

- **Call:** `m.f64.fTestVariances(x, y)` for double precision. `m.f32.fTestVariances(x, y)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `x`: type `&[T]`; unit U; at least 2 finite values. - `y`: type `&[T]`; unit U; at least 2 finite values, not all equal.

- **Result:** `FTestResult`. `FTestResult` with `statistic` F = s1^2/s2^2 (no unit), `df1`, `df2`, `p_less` (lower tail), `p_greater` (upper tail) and `p_two_sided = min(1, 2 min(p_less, p_greater))`. The test is a definition, not read from a source.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. a sample has fewer than 2 values, a value is not finite, or the variance of `y` is 0.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.fTestVariances([1, 2, 4, 8], [1, 2, 3, 4])));
  // => {"statistic":5.75,"df1":3,"df2":3,"p_less":0.9076193454588434,"p_greater":0.09238065454115667,"p_two_sided":0.18476130908231334}
  ```

- **Method:** Divide the two sample variances and read both tails of the F distribution with `n1 - 1` and `n2 - 1` degrees of freedom.

### `levene`

- **In plain words:** Check whether several groups have the same spread. Choose the centre of each group: the mean, the median or a trimmed mean.

- **Call:** `m.f64.levene(groups, centre, trim)` for double precision. `m.f32.levene(groups, centre, trim)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values. - `centre`: type `Centre<T>`; `Mean`, `Median` or `Trimmed(fraction)` with fraction in [0, 1/2). - `work`: type `&mut [T]`; at least N elements, N the total number of values.

- **Result:** `LeveneResult`. `LeveneResult` with `statistic` W, `df1 = k - 1`, `df2 = N - k` and `p`, the upper tail of F. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.10.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, `work` is too short, the trim fraction is invalid, or all Z values are equal.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.levene([[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]], "median")));
  // => {"statistic":0.06639487478159582,"df1":2,"df2":12,"p":0.9361025880088414}
  ```

- **Method:** Replace each value by its distance from the centre of its group, then run a one-way analysis of variance on these distances and read the upper tail of F.

### `brownForsythe`

- **In plain words:** Check whether several groups have the same spread, with the median as the centre of each group. It is the Levene test with the median.

- **Call:** `m.f64.brownForsythe(groups)` for double precision. `m.f32.brownForsythe(groups)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values. - `work`: type `&mut [T]`; at least N elements, N the total number of values.

- **Result:** `LeveneResult`. The same `LeveneResult` as `levene` with the median centre. No unit.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. the inputs of `levene` are invalid.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.brownForsythe([[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]])));
  // => {"statistic":0.06639487478159582,"df1":2,"df2":12,"p":0.9361025880088414}
  ```

- **Method:** Run `levene` with the median as the centre.

### `bartlett`

- **In plain words:** Check whether several groups have the same variance with Bartlett's test. It is sensitive to data that are not bell-shaped.

- **Call:** `m.f64.bartlett(groups)` for double precision. `m.f32.bartlett(groups)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `groups`: type `&[&[T]]`; unit U; at least 2 groups of at least 2 finite values, none constant.

- **Result:** `BartlettResult`. `BartlettResult` with `statistic` T, `df = k - 1` and `p`, the upper tail of chi-square. No unit. Source: NIST/SEMATECH e-Handbook, section 1.3.5.7.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. there are fewer than 2 groups, a group has fewer than 2 values, a value is not finite, or a group has zero variance.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.bartlett([[6.9, 5.4, 5.8, 4.6, 4.0], [8.3, 6.8, 7.8, 9.2, 6.5], [8.0, 10.5, 8.1, 6.9, 9.3]])));
  // => {"statistic":0.233679716207015,"df":2,"p":0.8897276644308412}
  ```

- **Method:** Compare the pooled log variance with the log variances of the groups, divide by the correction term, and read the upper tail of chi-square with `k - 1` degrees of freedom.

### `bartlettFromSummary`

- **In plain words:** Run Bartlett's test when you have only the size and the variance of each group.

- **Call:** `m.f64.bartlettFromSummary(n, variance)` for double precision. `m.f32.bartlettFromSummary(n, variance)` takes the same arguments and rounds to single precision. A group list is an array of arrays or typed arrays.

- **Inputs:** - `n`: type `&[usize]`; the size of each group, at least 2. - `variance`: type `&[T]`; unit U squared; the sample variance of each group (divisor n - 1), finite and above 0.

- **Result:** `BartlettResult`. The same `BartlettResult` as `bartlett`. No unit.

- **Errors:** The call throws a `StatsError` with the code `invalid_input` or `no_value` when a rule is broken. there are fewer than 2 groups, `n` and `variance` differ in length, a size is below 2, or a variance is not finite and above 0.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.bartlettFromSummary([5, 5, 5], [1.0, 1.21, 2.25])));
  // => {"statistic":0.6770118825597972,"df":2,"p":0.7128345442267578}
  ```

- **Method:** The same as `bartlett`, from the sizes and variances.

### `chiSquareIndependence`
- **In plain words:** Check whether the rows and the columns of a table of counts are independent. Use this to compare how a count splits across groups.

- **Call:** `m.f64.chiSquareIndependence(table, rows, cols, yates)` for double precision. `m.f32.chiSquareIndependence(table, rows, cols, yates)` takes the same arguments and rounds to single precision. **Inputs:** `table`: counts, row by row, `rows * cols` whole numbers, each row and column sum above 0 (unit-free). `rows`, `cols`: sizes, each at least 2. `yates`: true applies the continuity correction; for a 2 by 2 table only. A slice is a number array or a typed array.
- **Result:** `CategoricalTest`. A `CategoricalTest` with `statistic`, `df`, `p_value` in [0, 1] and `min_expected`, all unit-free. An independent table gives 0 and 1. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. The table has the wrong length, a zero row or column sum, a zero total, or a total above 2^32 - 1 (the module has 32-bit sizes); `rows` or `cols` is below 2; `yates` is set for a table that is not 2 by 2. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.chiSquareIndependence([10, 20, 30, 40], 2, 2, false)));
  // => {"statistic":0.7936507936507936,"df":1,"p_value":0.37299848361348714,"min_expected":12}
  ```
### `expectedCounts`
- **In plain words:** Compute the counts that a table would hold if its rows and columns were independent. Use this to see which cells differ most from independence.

- **Call:** `m.f64.expectedCounts(table, rows, cols)` for double precision. `m.f32.expectedCounts(table, rows, cols)` takes the same arguments and rounds to single precision. **Inputs:** `table`: counts, row by row, `rows * cols` whole numbers (unit-free). `rows`, `cols`: sizes, each at least 2. A slice is a number array or a typed array.
- **Result:** `number[]`. The expected counts, row by row, `rows * cols` unit-free values. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. The table is rejected for the reasons of `chiSquareIndependence`. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.expectedCounts([10, 20, 30, 40], 2, 2)));
  // => [12,18,28,42]
  ```
### `chiSquareGof`
- **In plain words:** Check whether counts in classes match the counts that you expected. Use this to test a model for the shares of the classes.

- **Call:** `m.f64.chiSquareGof(observed, expected, estimatedParameters)` for double precision. `m.f32.chiSquareGof(observed, expected, estimatedParameters)` takes the same arguments and rounds to single precision. **Inputs:** `observed`: counts per class, whole numbers (unit-free). `expected`: expected counts, finite and above 0, same length (unit-free). `estimatedParameters`: how many parameters of the model were fitted, a whole number (unit-free). A slice is a number array or a typed array.
- **Result:** `CategoricalTest`. The statistic, the degrees of freedom, the p-value in [0, 1] and the smallest expected count. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. `observed` and `expected` differ in length or are too short, an expected count is not above 0, or the degrees of freedom are below 1. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.chiSquareGof([6, 4], [5, 5], 0)));
  // => {"statistic":0.4,"df":1,"p_value":0.5270892568655381,"min_expected":5}
  ```
### `chiSquareGofUniform`
- **In plain words:** Check whether counts in classes are spread evenly. Use this to test for equal shares, for example the faces of a die.

- **Call:** `m.f64.chiSquareGofUniform(observed)` for double precision. `m.f32.chiSquareGofUniform(observed)` takes the same arguments and rounds to single precision. **Inputs:** `observed`: counts per class, at least two, whole numbers (unit-free). A slice is a number array or a typed array.
- **Result:** `CategoricalTest`. The statistic, the degrees of freedom, the p-value in [0, 1] and the smallest expected count. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. There are fewer than two classes or the total is 0. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.chiSquareGofUniform([5, 5])));
  // => {"statistic":0,"df":1,"p_value":1,"min_expected":5}
  ```
### `gTestGof`
- **In plain words:** Check whether counts in classes match the counts that you expected, with the likelihood-ratio form. Use this when you prefer G to chi-square.

- **Call:** `m.f64.gTestGof(observed, expected, estimatedParameters)` for double precision. `m.f32.gTestGof(observed, expected, estimatedParameters)` takes the same arguments and rounds to single precision. **Inputs:** `observed`: counts per class, whole numbers (unit-free). `expected`: expected counts, finite and above 0, same length (unit-free). `estimatedParameters`: how many parameters were fitted (unit-free). A slice is a number array or a typed array.
- **Result:** `CategoricalTest`. The G statistic, the degrees of freedom, the p-value in [0, 1] and the smallest expected count. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. The lengths differ, an expected count is not above 0, or the degrees of freedom are below 1. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.gTestGof([5, 5], [5, 5], 0)));
  // => {"statistic":0,"df":1,"p_value":1,"min_expected":5}
  ```
### `gTestIndependence`
- **In plain words:** Check whether the rows and the columns of a table of counts are independent, with the likelihood-ratio form. Use this when you prefer G to chi-square.

- **Call:** `m.f64.gTestIndependence(table, rows, cols)` for double precision. `m.f32.gTestIndependence(table, rows, cols)` takes the same arguments and rounds to single precision. **Inputs:** `table`: counts, row by row, `rows * cols` whole numbers (unit-free). `rows`, `cols`: sizes, each at least 2. A slice is a number array or a typed array.
- **Result:** `CategoricalTest`. The G statistic, the degrees of freedom (rows - 1)(cols - 1), the p-value in [0, 1] and the smallest expected count. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. The table is rejected for the reasons of `chiSquareIndependence`. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.gTestIndependence([10, 20, 30, 40], 2, 2)));
  // => {"statistic":0.8043486460964864,"df":1,"p_value":0.36979636792989545,"min_expected":12}
  ```
### `cramersV`
- **In plain words:** Measure how strongly the rows and the columns of a table of counts are associated. Use this to compare association across tables of different sizes.

- **Call:** `m.f64.cramersV(table, rows, cols)` for double precision. `m.f32.cramersV(table, rows, cols)` takes the same arguments and rounds to single precision. **Inputs:** `table`: counts, row by row, `rows * cols` whole numbers (unit-free). `rows`, `cols`: sizes, each at least 2. A slice is a number array or a typed array.
- **Result:** `number`. A unit-free value in [0, 1]. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. The table is rejected for the reasons of `chiSquareIndependence`. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.cramersV([10, 20, 30, 40], 2, 2)));
  // => 0.0890870806374748
  ```
### `phiCoefficient`
- **In plain words:** Measure the association of two yes/no variables, with a sign. Use this for a two-by-two table of counts.

- **Call:** `m.f64.phiCoefficient(a, b, c, d)` for double precision. `m.f32.phiCoefficient(a, b, c, d)` takes the same arguments and rounds to single precision. **Inputs:** `a`, `b`, `c`, `d`: the four cells of a 2 by 2 table, row by row, whole numbers (unit-free). A slice is a number array or a typed array.
- **Result:** `number`. A unit-free value in [-1, 1], with the sign of a d - b c. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. A row or column sum is 0, or a count is negative or not a whole number. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.phiCoefficient(10, 20, 30, 40)));
  // => -0.08908708063747481
  ```
### `mcnemar`
- **In plain words:** Check whether paired yes/no results changed in one direction more than in the other. Use this for before-and-after data on the same subjects.

- **Call:** `m.f64.mcnemar(b, c, exact)` for double precision. `m.f32.mcnemar(b, c, exact)` takes the same arguments and rounds to single precision. **Inputs:** `b`, `c`: the two discordant counts, whole numbers; b + c above 0 (unit-free). `exact`: true for the exact binomial p-value, false for the chi-square form. A slice is a number array or a typed array.
- **Result:** `TestResult`. The unit-free `statistic` and the `p_value` in [0, 1]. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. b + c is 0, a count is negative or not a whole number, or b + c is too large for the type. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.mcnemar(3, 9, true)));
  // => {"statistic":3,"p_value":0.14599609375}
  ```
### `pAdjust`
- **In plain words:** Correct many p-values at once, so that false findings stay under control. Use Bonferroni, Sidak, Holm or Holm-Sidak to control the chance of any false finding; use Benjamini-Hochberg or Benjamini-Yekutieli to control the share of false findings.

- **Call:** `m.f64.pAdjust(p, method)` for double precision. `m.f32.pAdjust(p, method)` takes the same arguments and rounds to single precision. **Inputs:** `p`: p-values, each in [0, 1], at least one (unit-free). `method`: `0` Bonferroni, `1` Sidak, `2` Holm, `3` Holm-Sidak, `4` Hochberg, `5` Benjamini-Hochberg, `6` Benjamini-Yekutieli. A slice is a number array or a typed array.
- **Result:** `number[]`. The adjusted p-values in the input order, each in [0, 1]. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. `p` is empty or holds a NaN, an infinite value or a value outside [0, 1], or `method` is not a code from 0 to 6. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.pAdjust([0.01, 0.04, 0.03, 0.005], 2)));
  // => [0.03,0.06,0.06,0.02]
  ```
### `reject`
- **In plain words:** Decide which tests stay significant after the correction, at a level you choose. It uses the same methods as `p_adjust`, applied to the p-values directly, and returns how many tests are rejected.

- **Call:** `m.f64.reject(p, alpha, method)` for double precision. `m.f32.reject(p, alpha, method)` takes the same arguments and rounds to single precision. **Inputs:** `p`: p-values, each in [0, 1], at least one (unit-free). `alpha`: the level, above 0 and below 1 (unit-free). `method`: the code of `pAdjust`, 0 to 6. A slice is a number array or a typed array.
- **Result:** `RejectResult`. `count`, the number of rejected tests, and `rejected`, one boolean for each p-value in the input order. **Errors:** The call throws a `StatsError` with the code `invalid_input` or `bad_call` when a rule is broken. `p` is empty or has a bad value, `alpha` is not in (0, 1), or `method` is not a code from 0 to 6. Read `e.input` and `e.reason`, then change that input.
- **Example:**
  ```js
  console.log(JSON.stringify(m.f64.reject([0.01, 0.04, 0.03, 0.005], 0.05, 5)));
  // => {"count":4,"rejected":[true,true,true,true]}
  ```

The file `stats.d.ts` also gives the types `Slice`, `Table`, `TestResult`, `Interval`, `KaplanMeier`, `KaplanMeierMean`,
`CensoredInterval`, `LogrankResult`, `CensoredKendall`, `RatioOfMeansResult`, `AdKSampleResult`, `CategoricalTest`, `RejectResult`, `Result`, `ErrorDetail` and `Functions`.

## Errors

A failed call throws a `StatsError`. It has these properties:

| Property | Contents |
|---|---|
| `status` | The full numeric status code. |
| `code` | The name of the error kind. |
| `input` | The name of the bad input. It can be empty. |
| `reason` | A text that tells the cause. |
| `detail` | A frozen record: `code`, `set`, `field`, `reason` and the numbers that are present. |

In `detail`, the properties `expected`, `found` and `index` are `bigint` values.
The numbers `expected_value` and `found_value` can also be present.

The low 8 bits of `status` give the kind. The other bits give the position of the parameter in the C library.
Thus use `code`, not `status`, to find the kind. Do not branch on the text of `reason`.

| Kind | `code` | Meaning |
|---|---|---|
| 1 | `invalid_input` | An input or an option is not valid. Correct the input that `input` names. |
| 2 | `no_value` | The inputs are valid, but there is no value. Use other data. |
| 3 | `null_pointer` | A required pointer is null. |
| 4 | `panic` | The C library caught an internal panic. |
| 5 | `unknown_error` | The error is not recognized. |
| 100 | `bad_call` | The call is wrong, for example an unknown name or a wrong argument count. |

A panic inside the module is a `WebAssembly.RuntimeError`, not a `StatsError`.

## Number types

- An input number is a JavaScript number. A `Float32Array` or a `Float64Array` is also valid.
- A table count is a safe integer or a `bigint`.
- A result is a JavaScript number, an array of numbers or a frozen object (`{ statistic, p_value }` or `{ lower, upper }`).
- The `f64` members compute in double precision. The `f32` members compute in single precision and round each result to `f32`.
- The package has no units. A mean, a median or a quantile has the unit of your data. A variance has the
  square of that unit. Correlations and p-values have no unit.
- A successful NaN result is always the positive quiet NaN.
- Use one module instance in each thread. Calls on one instance are synchronous.

## Accuracy

- What was compared: the results of this package and the results of the native build, for all the test inputs of the
  library, with the `f64` and the `f32` members.
- How: a test replays the inputs under Node and compares every bit of every result.
- The largest error: 0. Every result bit equals the native result.
- The 32-bit address space of the module does not reduce the count limit of the exact Mann-Whitney test.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/CHANGELOG.md).

### 0.1.1 (2026-12-12)

- Released `@ricemath/stats` on npm for JavaScript and TypeScript programs.
- The package gives access to 48 statistics functions (the histogram and regression functions are not yet included) through WebAssembly.
- Functions cover typical values, spread, percentiles, ranks, group comparisons and correlations.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

## Technical notes

- The module ABI, the rules of the wrapper and the build from source are in
  [docs/wasm.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/docs/wasm.md).
- The gate builds the module, checks the types, replays the test inputs under Node and runs every example of this page.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-descriptive-stats/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


## Number types

The plain names use JavaScript numbers. For example, `m.f64.mean([1, 2, 3])` returns `2`.
Add `F32` to round each real input and each real result to single precision:
`m.f64.meanF32([1, 2, 3])` returns `2`. Options and counts keep their integer meaning.
Add `Ratio` to pass integers as bigint or fractions with bigint parts, mixed in the same call:
`m.f64.meanRatio([1n, { num: 5n, den: 2n }, 4n])` returns `2.5`.
Every ratio form currently listed has a rounded result. An exact result, if added to the list,
would have bigint `num` and `den` fields. Ratio parts must fit signed 64-bit integers;
a zero denominator and an integer ratio that cannot be represented exactly as a number are errors.
Arrays are converted by JavaScript before the existing packed call; no extra allocation is needed
inside the statistics library. The old `m.f32` methods remain available.

<!-- BEGIN NUMBER FORM EXCEPTIONS -->
The following core functions have no plain packed binding, so their forms are absent: `mean_batch`, `weighted_mean_batch`, `pearson_batch`, `batch_kernel`, `force_scalar_kernel`, `ks_one_sample_work_len`, `fit_work_len`, `theil_sen_work_len`.
Forms marked `-` in the shared table are not offered: `anova_one_way` (ratio: the groups are a list of lists; uncertain: to do); `kruskal_wallis` (ratio: the groups are a list of lists; uncertain: to do); `autocovariance_biased` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `autocovariance_unbiased` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `autocorrelation_biased` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `autocorrelation_unbiased` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `batch_kernel` (no real number); `force_scalar_kernel` (no real number); `chi_square_independence` (no real parameter); `expected_counts` (no real number); `chi_square_gof_uniform` (no real parameter); `g_test_independence` (no real parameter); `cramers_v` (no real parameter); `phi_coefficient` (no real parameter); `mcnemar` (no real parameter); `kaplan_meier` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `spearman_test` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `spearman` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `kendall_tau_b_merge` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `ks_one_sample_work_len` (no real number); `ks_one_sample` (no real parameter); `kolmogorov_exact_sf` (ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `ks_two_sample` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `kuiper_one_sample` (no real parameter); `kuiper_two_sample` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `anderson_darling_one_sample` (no real parameter); `anderson_darling_k_sample` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `fisher_exact` (no real parameter); `fisher_conditional_odds_ratio` (no real parameter); `histogram_density` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `histogram_equal_density` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `histogram_weighted` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `histogram_weighted_density` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `bin_width_freedman_diaconis` (no real parameter); `trimmed_mean` (ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `winsorized_mean` (ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `hodges_lehmann` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `hodges_lehmann_shift` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `mann_whitney` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `sort_values` (no real number); `median` (no real parameter); `rank` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `p_adjust` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `quantile` (uncertain: list input, use Monte Carlo of the caller; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `iqr` (no real parameter); `weighted_quantile` (uncertain: list input, use Monte Carlo of the caller; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `weighted_median` (no real parameter); `fit_work_len` (no real number); `poly_fit` (uncertain: list input, use Monte Carlo of the caller; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `multi_fit` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `theil_sen_work_len` (no real number); `theil_sen` (uncertain: list input, use Monte Carlo of the caller; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `mad` (no real parameter); `mad_normal` (no real parameter); `sn` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `qn` (uncertain: to do; ratio: off, the generated test has an unused variable for the `&mut [f64]` argument); `levene` (uncertain: to do; ratio and integer: nested group slices are not supported by the generator); `brown_forsythe` (uncertain: to do; ratio and integer: nested group slices are not supported by the generator); `bartlett` (uncertain: to do; ratio and integer: nested group slices are not supported by the generator); `describe_sample` (uncertain: list input, use Monte Carlo of the caller; ratio and integer: generated scratch tests have unused f32 buffers and fail strict lint compilation); `wilcoxon` (uncertain: to do; ratio and integer: generated scratch tests have unused f32 buffers and fail strict lint compilation).
