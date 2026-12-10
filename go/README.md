# stats

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/descriptive-stats.svg)](https://pkg.go.dev/ricemath.com/descriptive-stats)

Package `stats` calculates order statistics, quantiles, moments, robust location and scale, rank tests, Fisher exact tests and correlation coefficients for `float32` and `float64`. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/descriptive-stats@latest
```

The module needs Go 1.24 or later. It uses the standard library only. It needs no cgo and no other module.

## Example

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

## Functions

| Go function | Result and behaviour |
|---|---|
| `SortValues` | U; sorts in place, empty input allowed |
| `Median` | U; sorts in place |
| `Rank` | 1; writes out, needs n order indexes and n output values |
| `Quantile` | U; sorts in place, types 1–9 |
| `QuantileSorted` | U; checks ascending input |
| `Iqr` | U; sorts in place |
| `WeightedQuantile` | U; sorts data and weights together |
| `WeightedQuantileSorted` | U; checks ascending input |
| `WeightedMedian` | U; weighted quantile at 1/2, sorts both slices |
| `Mean` | U; corrected two-pass mean |
| `Variance` | U²; biased or corrected |
| `Skewness` | 1; biased or corrected |
| `Kurtosis` | 1; excess kurtosis, biased or corrected |
| `WeightedMean` | U; nonnegative weights with positive finite sum |
| `WeightedVariance` | U²; denominator W = sum of weights |
| `WeightedVarianceFrequency` | U²; denominator W − 1 |
| `WeightedVarianceReliability` | U²; denominator W − sum(w²)/W |
| `TrimmedMean` | U; sorts in place, cut proportion in [0, 1/2) |
| `WinsorizedMean` | U; sorts in place, replaces tails for calculation |
| `HodgesLehmann` | U; Walsh median, scratch n(n+1)/2 |
| `HodgesLehmannShift` | U; median of x−y, scratch len(x)*len(y) |
| `Mad` | U; sorts data, scratch n |
| `MadNormal` | U; normal-consistent MAD, sorts data, scratch n |
| `Sn` | U; scratch 2n, asymptotic constant |
| `Qn` | U; scratch n(n−1)/2, asymptotic constant |
| `MannWhitney` | 1; U of x and p-value |
| `Wilcoxon` | 1; positive rank sum T+ and p-value |
| `FisherExact` | 1; sample odds ratio and p-value of a 2×2 uint64 table |
| `FisherConditionalOddsRatio` | 1; conditional odds estimate |
| `FisherOddsRatioInterval` | 1; conditional odds confidence bounds |
| `Pearson` | 1; coefficient |
| `PearsonTest` | 1; coefficient and Student-t p-value |
| `Spearman` | 1; coefficient, scratch 3n |
| `SpearmanTest` | 1; coefficient and asymptotic Student-t p-value, scratch 3n |
| `KendallTauB` | 1; quadratic pair counting |
| `KendallTauBMerge` | 1; O(n log n), scratch 3n |
| `Float` | Float type set; Rust trait operations are internal Go helpers |
| `error` | Go error interface |
| `MadNormalConstant` | Normal MAD multiplier |
| `SnNormalConstant` | Asymptotic Sn multiplier |
| `QnNormalConstant` | Asymptotic Qn multiplier |

| Type or item | Meaning |
|---|---|
| `Float` | Type set `~float32 \| ~float64` |
| `TestResult[T]` | Result of a test: `Statistic` and `PValue` |
| `QuantileType` | Hyndman-Fan quantile type, `QuantileTypeType1` to `QuantileTypeType9` |
| `Bias` | `BiasBiased` or `BiasCorrected` |
| `TieMethod` | Rank tie handling |
| `Alternative` | `AlternativeTwoSided`, `AlternativeLess`, `AlternativeGreater` |
| `Method` | `MethodExact` or `MethodAsymptotic` |
| `ZeroMethod` | Wilcoxon zero handling |
| `InvalidInputError`, `NoValueError` | Error types |
| `Version` | Library version string |

## Errors

The sentinels are `ErrInvalidInput` and `ErrNoValue`. Use `errors.Is` to classify an error. Use `errors.As` with `*InvalidInputError` or `*NoValueError` to read its fields. The error texts are `invalid input {name}: {reason}` and `no value: {reason}`.

## Accuracy

The Go code takes the steps of the Rust code. A Go result can differ from Rust in the last bits. The tests keep every result within the tolerance of its fixture row.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/descriptive-stats
- https://github.com/ricemath/ricemath-descriptive-stats/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
