# Go package stats

## Status

Every public Rust statistics function has a pure Go port. The package is ready for its first tag `go/vX.Y.Z`.

| Part | Status |
|---|---|
| 1 | done |
| 2 | done |
| 3 | done |
| 4 | done |
| 5 | done |
| 6 | done |
| 7 | done |
| 8 | done |

## Use

The module path is `ricemath.com/descriptive-stats`; its package name is `stats`. It requires Go 1.24 or newer and uses the standard library only. There is no third-party module dependency. Install it from the module proxy:

```sh
go get ricemath.com/descriptive-stats@latest
```

Import with `import stats "ricemath.com/descriptive-stats"`. See [go/README.md](../go/README.md) for the module page.

The library itself has no `require` directive or `go.sum`. Run `go doc` inside `go/` for signatures.

## API

Generic functions accept `float32` and `float64` through the type set `Float`, defined as `interface{ ~float32 | ~float64 }`. Named types with either underlying type also work. Slice arguments normally infer the type; calls such as `FisherExact[float64]` select it explicitly because the table holds integers. Functions return `(value, error)`; `SortValues` and `Rank` return only an error, and `FisherOddsRatioInterval` returns `(lower, upper, error)`.

The package is unit-neutral. In the table, U is the input data unit, U² is its square, and 1 means dimensionless. Correlations permit different units for x and y; paired differences and shifts require compatible units. Weights, proportions, ranks, counts, probabilities, odds ratios, and option values are dimensionless.

| Rust function | Go function | Result units and behavior |
|---|---|---|
| `sort_values` | `SortValues` | U; sorts in place, empty input allowed |
| `median` | `Median` | U; sorts in place |
| `rank` | `Rank` | 1; writes out, needs n order indexes and n output values |
| `quantile` | `Quantile` | U; sorts in place, types 1–9 |
| `quantile_sorted` | `QuantileSorted` | U; checks ascending input |
| `iqr` | `Iqr` | U; sorts in place |
| `weighted_quantile` | `WeightedQuantile` | U; sorts data and weights together |
| `weighted_quantile_sorted` | `WeightedQuantileSorted` | U; checks ascending input |
| `weighted_median` | `WeightedMedian` | U; weighted quantile at 1/2, sorts both slices |
| `mean` | `Mean` | U; corrected two-pass mean |
| `variance` | `Variance` | U²; biased or corrected |
| `skewness` | `Skewness` | 1; biased or corrected |
| `kurtosis` | `Kurtosis` | 1; excess kurtosis, biased or corrected |
| `weighted_mean` | `WeightedMean` | U; nonnegative weights with positive finite sum |
| `weighted_variance` | `WeightedVariance` | U²; denominator W = sum of weights |
| `weighted_variance_frequency` | `WeightedVarianceFrequency` | U²; denominator W − 1 |
| `weighted_variance_reliability` | `WeightedVarianceReliability` | U²; denominator W − sum(w²)/W |
| `trimmed_mean` | `TrimmedMean` | U; sorts in place, cut proportion in [0, 1/2) |
| `winsorized_mean` | `WinsorizedMean` | U; sorts in place, replaces tails for calculation |
| `hodges_lehmann` | `HodgesLehmann` | U; Walsh median, scratch n(n+1)/2 |
| `hodges_lehmann_shift` | `HodgesLehmannShift` | U; median of x−y, scratch len(x)*len(y) |
| `mad` | `Mad` | U; sorts data, scratch n |
| `mad_normal` | `MadNormal` | U; normal-consistent MAD, sorts data, scratch n |
| `sn` | `Sn` | U; scratch 2n, asymptotic constant |
| `qn` | `Qn` | U; scratch n(n−1)/2, asymptotic constant |
| `mann_whitney` | `MannWhitney` | 1; U of x and p-value |
| `ratio_of_means` | `RatioOfMeans` | `RatioResult`; ratio, df, t quantile are 1; limits of mean(x)/mean(y); an absent limit is NaN |
| `ratio_of_means_from_summary` | `RatioOfMeansFromSummary` | `RatioResult`; same, from mean, sd and count of each group |
| `ratio_of_means_paired` | `RatioOfMeansPaired` | `RatioResult`; same, for paired samples |
| `t_test_one_sample` | `TTestOneSample` | `TTestResult`; statistic, df, three p-values, estimate, standard error and interval |
| `t_test_two_sample` | `TTestTwoSample` | `TTestResult`; `VariancesPooled` or `VariancesWelch` |
| `t_test_paired` | `TTestPaired` | `TTestResult`; test of x - y against 0 |
| `t_test_one_sample_from_summary` | `TTestOneSampleFromSummary` | `TTestResult`; from mean, sd and count |
| `t_test_two_sample_from_summary` | `TTestTwoSampleFromSummary` | `TTestResult`; from mean, sd and count of each group |
| `cohen_d` | `CohenD` | 1; standardized mean difference |
| `hedges_g` | `HedgesG` | 1; Cohen's d with the small-sample correction |
| `anova_one_way` | `AnovaOneWay` | `AnovaResult`; sums of squares, df, F, p-value, eta and omega squared |
| `anova_one_way_from_summary` | `AnovaOneWayFromSummary` | `AnovaResult`; from count, mean and sd of each group |
| `kruskal_wallis` | `KruskalWallis` | `KruskalWallisResult`; H, df, p-value, tie correction; scratch 2N and order N |
| `f_test_variances` | `FTestVariances` | `FTestResult`; F and three p-values |
| `levene` | `Levene` | `LeveneResult`; `Centre` picks mean, median or trimmed mean; work N |
| `brown_forsythe` | `BrownForsythe` | `LeveneResult`; Levene with the median; work N |
| `bartlett` | `Bartlett` | `BartlettResult`; statistic, df, p-value |
| `bartlett_from_summary` | `BartlettFromSummary` | `BartlettResult`; from count and variance of each group |
| `kaplan_meier` | `KaplanMeier` | steps, U and 1; product-limit estimate with Greenwood variance, order len(values) |
| `kaplan_meier_at` | `KaplanMeierAt` | 1; estimate at one point |
| `kaplan_meier_quantile` | `KaplanMeierQuantile` | U; smallest step value with estimate at least p |
| `kaplan_meier_mean` | `KaplanMeierMean` | U and U²; mean, variance and a restricted flag |
| `kaplan_meier_interval` | `KaplanMeierInterval` | 1; interval of ln(-ln P) kept inside [0, 1] |
| `logrank_test` | `LogrankTest` | 1; log-rank or Gehan test of two samples with limits, order len(x)+len(y) |
| `generalized_kendall` | `GeneralizedKendall` | 1; Kendall association when x, y or both have limits |
| `kolmogorov_sf` | `KolmogorovSF` | 1; upper tail of the Kolmogorov limit law |
| `kuiper_sf` | `KuiperSF` | 1; upper tail of the Kuiper limit law |
| `kolmogorov_exact_sf` | `KolmogorovExactSF` | 1; exact upper tail for n values, scratch 3(2k−1)² |
| `ks_one_sample_work_len` | `KSOneSampleWorkLen` | count; scratch length for the exact one-sample test |
| `ks_one_sample` | `KSOneSample` | 1; Kolmogorov-Smirnov test of model CDF values, sorts in place |
| `ks_two_sample` | `KSTwoSample` | 1; Kolmogorov-Smirnov test of two samples, scratch m+n (exact: m+2n+1) |
| `kuiper_one_sample` | `KuiperOneSample` | 1; Kuiper test of model CDF values, sorts in place |
| `kuiper_two_sample` | `KuiperTwoSample` | 1; Kuiper test of two samples, scratch m+n |
| `anderson_darling_sf` | `AndersonDarlingSF` | 1; upper tail of the Anderson-Darling limit law, copies 1 to 1000 |
| `anderson_darling_sf_at` | `AndersonDarlingSFAt` | 1; same with the contour position c given |
| `anderson_darling_one_sample` | `AndersonDarlingOneSample` | 1; Anderson-Darling test of model CDF values in (0, 1) |
| `anderson_darling_k_sample` | `AndersonDarlingKSample` | 1; k-sample Anderson-Darling test, scratch 2N, four values |
| `wilcoxon` | `Wilcoxon` | 1; positive rank sum T+ and p-value |
| `fisher_exact` | `FisherExact` | 1; sample odds ratio and p-value of a 2×2 uint64 table |
| `fisher_conditional_odds_ratio` | `FisherConditionalOddsRatio` | 1; conditional odds estimate |
| `fisher_odds_ratio_interval` | `FisherOddsRatioInterval` | 1; conditional odds confidence bounds |
| `pearson` | `Pearson` | 1; coefficient |
| `pearson_test` | `PearsonTest` | 1; coefficient and Student-t p-value |
| `spearman` | `Spearman` | 1; coefficient, scratch 3n |
| `spearman_test` | `SpearmanTest` | 1; coefficient and asymptotic Student-t p-value, scratch 3n |
| `kendall_tau_b` | `KendallTauB` | 1; quadratic pair counting |
| `kendall_tau_b_merge` | `KendallTauBMerge` | 1; O(n log n), scratch 3n |

Public types, variants, helpers, and constants map as follows. Option constants carry their type prefix in Go; use the documented constants as valid options.

| Rust type, variant, or item | Go name | Meaning |
|---|---|---|
| `Float` | `Float` | Float type set; Rust trait operations are internal Go helpers |
| `f32`, `f64` | `float32`, `float64` | Two supported widths |
| `TestResult<T>` | `TestResult[T]` | Fields `statistic` → `Statistic`, `p_value` → `PValue` |
| `QuantileType`, `QuantileType::Type1` … `Type9` | `QuantileType`, `QuantileTypeType1` … `QuantileTypeType9` | Hyndman-Fan quantile choice; Nine quantile constants |
| `QuantileType::from_number` | `QuantileTypeFromNumber` | Returns (option, bool), false outside 1–9 |
| `QuantileType::number` | `QuantileType.Number` | Returns 1–9, or 0 for an invalid Go value |
| `Bias`, `Bias::Biased`, `Bias::Corrected` | `Bias`, `BiasBiased`, `BiasCorrected` | Moment normalization; Population or corrected moments |
| `TieMethod`, `TieMethod::Average`, `Min`, `Max`, `Dense`, `Ordinal` | `TieMethod`, `TieMethodAverage`, `TieMethodMin`, `TieMethodMax`, `TieMethodDense`, `TieMethodOrdinal` | Rank tie handling; Rank rules |
| `Alternative`, `Alternative::TwoSided`, `Less`, `Greater` | `Alternative`, `AlternativeTwoSided`, `AlternativeLess`, `AlternativeGreater` | Alternative hypothesis; Tail choices |
| `Method`, `Method::Exact`, `Asymptotic` | `Method`, `MethodExact`, `MethodAsymptotic` | Rank-test algorithm; Exact distribution or normal approximation |
| `ZeroMethod`, `ZeroMethod::Wilcox`, `Pratt`, `Zsplit` | `ZeroMethod`, `ZeroMethodWilcox`, `ZeroMethodPratt`, `ZeroMethodZsplit` | Wilcoxon zero handling; Drop, omit ranks, or split ranks |
| `Error` | `error` | Go error interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` | Invalid argument |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` | Valid inputs without a finite result |
| `MAD_NORMAL` | `MadNormalConstant` | Normal MAD multiplier |
| `SN_NORMAL` | `SnNormalConstant` | Asymptotic Sn multiplier |
| `QN_NORMAL` | `QnNormalConstant` | Asymptotic Qn multiplier |
| Cargo package version | `Version` | Library version string |

All six option types implement `String()`. Go uses `int` for slice indexes, including the caller’s `order` buffer. Functions needing scratch use caller storage of the stated length. For Mann-Whitney it is m+n for the approximation, or max(m+n, floor(mn/2)+1) for exact. Wilcoxon needs n for the approximation, or max(n, floor(r(r+1)/4)+1) for exact, where r excludes zeros under Wilcox. Exact methods reject ties and counts outside the float type’s exact range. Data must be finite. Signed zeros compare equal for ties; sorting puts −0 first. See each function’s Go doc comment for input limits and error order.

## Ratio of means

`RatioOfMeans(x, y, v, confidence)`, `RatioOfMeansFromSummary(mean1, sd1, n1, mean2, sd2, n2, v, confidence)` and `RatioOfMeansPaired(x, y, confidence)` give honest limits for mean(x) / mean(y) (Fieller's method). `v` is `VariancesPooled` or `VariancesWelch`. The result is a `RatioResult[T]` with `Ratio`, `DF`, `TQuantile`, `Kind`, `Lower` and `Upper`.

`Kind` is `RatioBounded`, `RatioOutside`, `RatioAtMost`, `RatioAtLeast` or `RatioUnlimited`. A limit that does not exist is NaN, never a number: `RatioAtMost` has no `Lower`, `RatioAtLeast` has no `Upper`, and `RatioUnlimited` has neither. Test `HasLower()` and `HasUpper()`, or read `Kind`. See the [guide](guide/ratio-of-means.md).

## Errors

The two sentinels are `ErrInvalidInput` and `ErrNoValue`. Use `errors.Is(err, stats.ErrInvalidInput)` or `errors.Is(err, stats.ErrNoValue)` to classify an error, including one wrapped with `%w`. Use `errors.As` with a `*stats.InvalidInputError` or `*stats.NoValueError` variable to read its fields. The checked error example below shows both operations.

`InvalidInputError` exposes `Name` and `Reason`; `NoValueError` exposes `Reason`. Their `Error()` strings match the Rust `Display` texts exactly: `invalid input {name}: {reason}` and `no value: {reason}`.

Invalid data, probabilities, weights, counts, or short buffers produce invalid input errors. Zero variance for a correlation or an overflowing finite result produces no value. Fisher odds estimates and bounds may legitimately be infinite or NaN at boundary tables; consult the function comments.

## Results and bits

The Go functions take the steps of the Rust code. Go’s `math` transcendental functions are not the Rust `libm` algorithms. Go also computes the float32 transcendental operations in float64 and then narrows the result. A Go result can differ from Rust in the last bits: results are not promised to be bit-identical.

The Go tests hold every replayed result within the tolerance of its fixture row, using the same bounds as the Rust tests: |y−o| ≤ k·eps·scale. Route X also checks |y−x| ≤ k·eps·scale + |x−o| where a reference is present. The fixture row defines k and scale; eps is 2⁻²³ or 2⁻⁵² for the selected width.

Products that feed a sum are written `T(x*y) + z` so no architecture fuses them into an FMA. The explicit type conversion forces the product’s rounding. This rule does not remove deliberate `math.FMA` calls used for exact product residuals. Quantile jumps and trimmed cut counts follow the exact binary probability product. Sn and Qn use asymptotic consistency constants, without small-sample corrections.

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, with samples from `tests/fixtures/samples.tsv`, against the same oracle bounds as Rust. Additional tables under `tests/data/` replay `correlation_tests.tsv`, `kendall_merge.tsv`, `odds_ratio.tsv`, `weighted_variance.tsv`, and `weighted_quantile.tsv`, with their `_f32.tsv` counterparts for float32. Properties check symmetries, permutations, shift and scale behavior, error cases, and limits for both float widths.

From the checkout root, run `nice -n 10 tools/gate.sh`. Its Go steps run the following commands (optional tools are skipped when absent):

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run "^$" -bench . -benchtime 1x ./...)
```

Formatting commands must print nothing. `golangci-lint` reads `go/.golangci.yml`. The gate disables module downloads with `GOTOOLCHAIN=local GOPROXY=off GOWORK=off` and clears `GOFLAGS`. If no C compiler is installed, it runs tests and benchmarks with `CGO_ENABLED=0`, skipping the race detector. It also cross builds:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

The linux/s390x target checks a big-endian build; target executables are not run. Focused checks: `cd go && go test -race -run "Example|Docs" -v ./...`.

## Example

The following snippets are the marked bodies of `ExamplePearsonTest` and `Example_errors` in `go/example_test.go`. They use the imports `errors`, `fmt`, `math`, and the `stats` alias above. Each snippet runs inside an example function. The first uses the first good `pearson` pair in `values.tsv`, since that file has no `pearson_test` row, with a two-sided alternative. The second uses the first `sort_values` error row. The other checked examples use the first good fixture rows for `FisherExact`, `Mean`, and `TrimmedMean`. Values print to 10 significant digits. `go test` checks all five examples’ `Output` blocks.

```go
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
```

```go
err := stats.SortValues([]float64{1.0, math.NaN(), 2.0})
fmt.Printf("invalid input: %t\n", errors.Is(err, stats.ErrInvalidInput))
var invalid *stats.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("argument: %s\nreason: %s\n", invalid.Name, invalid.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
r=0.5002030369 p=0.004879784849
invalid input: true
argument: data
reason: every value must be finite (no NaN, no infinity)
error: invalid input data: every value must be finite (no NaN, no infinity)
```

## Running statistics

For values that arrive one at a time, `stats` has four types with fixed memory: `RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments`. Make one with `NewRunningMoments[float64]()` (and the same for the others; `NewExponentialMoments(alpha)` also returns an error). Each has `Push` for one value (a pair for the covariance), `Count`, the getters of the Rust type and `Reset`. `RunningMoments`, `RunningWeighted` and `RunningCovariance` have `Merge` to join two parts that were collected apart. `RunningMoments` has `PushSlice`, `Mean`, `Variance`, `VariancePopulation`, `StandardDeviation`, `StandardError`, `Skewness(bias)`, `Kurtosis(bias)`, `Min` and `Max`. `RunningWeighted` has `SumOfWeights`, `Mean` and `Variance`. `RunningCovariance` has `Covariance`, `Correlation`, `Slope` and `Intercept`. `ExponentialMoments` has `Mean`, `Variance` and `StandardDeviation`.

Units: a mean, minimum, maximum and standard deviation are in the unit of the data; a variance is in the unit squared; a skewness, a kurtosis and a correlation have no unit. A pushed value must be finite; otherwise `Push` returns an `InvalidInputError` for `x` (or `y`, `w`, `alpha`) and the state stays. A result that needs more values returns `ErrInvalidInput`; zero spread returns `ErrNoValue`. The tests replay `tests/data/streaming.tsv` with the tolerance of the Rust test (`go/streaming_test.go`).

```go
m := stats.NewRunningMoments[float64]()
for _, x := range []float64{1, 2, 4} {
	_ = m.Push(x)
}
mean, _ := m.Mean()
v, err := m.Variance()
fmt.Printf("%d %.4f %.4f %v\n", m.Count(), mean, v, err)
```

<!-- expected output of ExampleRunningMoments -->
```text
3 2.3333 2.3333 <nil>
```

### Running histogram, running quantiles and skip forms

`NewRunningHistogram(edges)` counts values in fixed bins (strictly increasing finite edges, at least two). `NewQuantileSketch(relativeError, minAbs, bins)` keeps percentiles of data that is too large for memory with a stated relative error (`relativeError` in (0, 1), `minAbs` above 0, `bins` at least 1 for each sign). Both have `Push`, `PushSlice` (one call takes the whole slice and checks every value first), `PushSliceSkipping`, `Merge`, `Count` and `Reset`. The histogram also has `Below`, `Above`, `Counts`, `Density` and `QuantileBins`. The sketch also has `Quantile` (a `SketchQuantile` with `Value` and `BoundHolds`), `RelativeError`, `CoveredRange` and `OutsideCount`. A merge of parts equals one pass. A bad parameter returns an `InvalidInputError` and never panics.

`PushSliceSkipping` (also on `RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments`) adds the finite values, skips the others and returns how many it skipped. The tests are in `go/streaming_quantiles_test.go`.

```go
data := make([]float64, 100)
for i := range data {
	data[i] = float64(i + 1)
}
whole, _ := stats.NewQuantileSketch[float64](0.01, 1, 512)
left, _ := stats.NewQuantileSketch[float64](0.01, 1, 512)
right, _ := stats.NewQuantileSketch[float64](0.01, 1, 512)
_ = whole.PushSlice(data)
_ = left.PushSlice(data[:40])
_ = right.PushSlice(data[40:])
_ = left.Merge(right)
a, _ := whole.Quantile(0.5)
b, _ := left.Quantile(0.5)
fmt.Println(left.Count(), a.BoundHolds, a == b)
```

<!-- expected output of ExampleQuantileSketch -->
```text
100 true true
```

## Regression, histograms, density estimates and autocorrelation

These 27 functions have the Rust names in Go style: `LinearFit`, `LinearFitWeighted`, `LinearFitOrigin`, `LinearBand`, `PolyFit`, `MultiFit`, `TheilSen`, `FitWorkLen`, `TheilSenWorkLen`, `HistogramCounts`, `HistogramDensity`, `HistogramEqualCounts`, `HistogramEqualDensity`, `HistogramWeighted`, `HistogramWeightedDensity`, `BinWidthSturges`, `BinWidthScott`, `BinWidthFreedmanDiaconis`, `BandwidthScott`, `BandwidthSilverman`, `KDEGaussian`, `KDEGaussianCDF`, `AutocovarianceBiased`, `AutocovarianceUnbiased`, `AutocorrelationBiased`, `AutocorrelationUnbiased` and `LjungBox`. No function is left out. They take `float32` or `float64` slices.

- A fit returns a struct: `LineFit` (`Slope`, `Intercept`, `SlopeSE`, `InterceptSE`, `Covariance`, `RSquared`, `ResidualSD`, `TSlope`, `PSlope`, `DF`), `OriginFit`, `Band`, `FitSummary` or `TheilSenFit`. The slope is in y per x. The intercept and the standard deviations are in y units. `RSquared`, `TSlope` and `PSlope` have no unit.
- `LinearFit(x, y)` is the plain call. `LinearFitWeighted` adds one weight for each point. `LinearBand(x, y, at, level)` adds the point and the confidence level (above 0, below 1).
- `PolyFit`, `MultiFit` and `TheilSen` need work memory that you give. Size it with `FitWorkLen(n, p)` or `TheilSenWorkLen(n)`.
- The histogram functions fill `counts` (one `int` for each bin) or `density` (one value for each bin, in 1 per data unit). The last bin includes its upper edge. A value outside the edges is not counted.
- The autocorrelation functions write the lags 0 to `maxLag` into `out`, which holds at least `maxLag+1` values. `LjungBox` returns the statistic Q. It gives no p-value.
- Errors: `*InvalidInputError` names the argument (for example `x`, `y`, `weights`, `level`, `edges`, `counts`, `bandwidth`, `max_lag`, `out`). `*NoValueError` means constant data or a result that is not finite.

```go
x := []float64{1, 2, 3, 4, 5, 6, 7, 8}
y := []float64{1.4375, 4.6875, 6.5625, 9.6875, 12.625, 16.125, 16.5, 20.1875}
fit, err := stats.LinearFit(x, y)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("slope=%.8g intercept=%.8g p=%.4g\n", fit.Slope, fit.Intercept, fit.PSlope)
_, err = stats.LinearFit(x[:2], y[:2])
fmt.Printf("two points: %v\n", err)
```

<!-- expected output of ExampleLinearFit -->
```text
slope=2.6421131 intercept=-0.91294643 p=3.502e-07
two points: invalid input x: has too few values
```
