# Changelog

All notable changes to this module are in this file. The form is that of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.1.1]

- First Go release.
- Order statistics: `SortValues`, `Median`, `Rank`, `Quantile`, `QuantileSorted`, `Iqr`, `WeightedQuantile`, `WeightedQuantileSorted`, `WeightedMedian`.
- Moments and means: `Mean`, `Variance`, `Skewness`, `Kurtosis`, `WeightedMean`, `WeightedVariance`, `WeightedVarianceFrequency`, `WeightedVarianceReliability`, `TrimmedMean`, `WinsorizedMean`.
- Robust location and scale: `HodgesLehmann`, `HodgesLehmannShift`, `Mad`, `MadNormal`, `Sn`, `Qn`.
- Tests: `MannWhitney`, `Wilcoxon`, `FisherExact`, `FisherConditionalOddsRatio`, `FisherOddsRatioInterval`.
- Correlation: `Pearson`, `PearsonTest`, `Spearman`, `SpearmanTest`, `KendallTauB`, `KendallTauBMerge`.
