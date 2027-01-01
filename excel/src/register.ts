import { load } from "../../wasm/js/stats.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

/** The single association table, using the ids in generated/functions.json. */
export const associations = {
  DESCRIBE_SAMPLE: functions.describeSample,
  COMPARE_TWO_GROUPS: functions.compareTwoGroups,
  COMPARE_PAIRED: functions.comparePaired,
  PEARSON_TEST: functions.pearsonTest,
  SPEARMAN_TEST: functions.spearmanTest,
  PEARSON: functions.pearson,
  SPEARMAN: functions.spearman,
  KENDALL_TAU_B: functions.kendallTauB,
  KENDALL_TAU_B_MERGE: functions.kendallTauBMerge,
  FISHER_EXACT: functions.fisherExact,
  FISHER_CONDITIONAL_ODDS_RATIO: functions.fisherConditionalOddsRatio,
  FISHER_ODDS_RATIO_INTERVAL: functions.fisherOddsRatioInterval,
  MANN_WHITNEY: functions.mannWhitney,
  MEAN: functions.mean,
  VARIANCE: functions.variance,
  SKEWNESS: functions.skewness,
  KURTOSIS: functions.kurtosis,
  WEIGHTED_MEAN: functions.weightedMean,
  WEIGHTED_VARIANCE: functions.weightedVariance,
  WEIGHTED_VARIANCE_FREQUENCY: functions.weightedVarianceFrequency,
  WEIGHTED_VARIANCE_RELIABILITY: functions.weightedVarianceReliability,
  SORT_VALUES: functions.sortValues,
  MEDIAN: functions.median,
  RANK: functions.rank,
  TRIMMED_MEAN: functions.trimmedMean,
  WINSORIZED_MEAN: functions.winsorizedMean,
  HODGES_LEHMANN: functions.hodgesLehmann,
  HODGES_LEHMANN_SHIFT: functions.hodgesLehmannShift,
  QUANTILE: functions.quantile,
  QUANTILE_SORTED: functions.quantileSorted,
  IQR: functions.iqr,
  WEIGHTED_QUANTILE: functions.weightedQuantile,
  WEIGHTED_QUANTILE_SORTED: functions.weightedQuantileSorted,
  WEIGHTED_MEDIAN: functions.weightedMedian,
  MAD: functions.mad,
  MAD_NORMAL: functions.madNormal,
  SN: functions.sn,
  QN: functions.qn,
  WILCOXON: functions.wilcoxon,
  T_TEST_ONE_SAMPLE: functions.tTestOneSample,
  T_TEST_TWO_SAMPLE: functions.tTestTwoSample,
  T_TEST_PAIRED: functions.tTestPaired,
  T_TEST_ONE_SAMPLE_FROM_SUMMARY: functions.tTestOneSampleFromSummary,
  T_TEST_TWO_SAMPLE_FROM_SUMMARY: functions.tTestTwoSampleFromSummary,
  COHEN_D: functions.cohenD,
  HEDGES_G: functions.hedgesG,
  ANOVA_ONE_WAY: functions.anovaOneWay,
  ANOVA_ONE_WAY_FROM_SUMMARY: functions.anovaOneWayFromSummary,
  KRUSKAL_WALLIS: functions.kruskalWallis,
  F_TEST_VARIANCES: functions.fTestVariances,
  LEVENE: functions.levene,
  BROWN_FORSYTHE: functions.brownForsythe,
  BARTLETT: functions.bartlett,
  BARTLETT_FROM_SUMMARY: functions.bartlettFromSummary,
  KOLMOGOROV_SF: functions.kolmogorovSf,
  KUIPER_SF: functions.kuiperSf,
  KOLMOGOROV_EXACT_SF: functions.kolmogorovExactSf,
  KS_ONE_SAMPLE: functions.ksOneSample,
  KS_TWO_SAMPLE: functions.ksTwoSample,
  KUIPER_ONE_SAMPLE: functions.kuiperOneSample,
  KUIPER_TWO_SAMPLE: functions.kuiperTwoSample,
  ANDERSON_DARLING_SF: functions.andersonDarlingSf,
  ANDERSON_DARLING_SF_AT: functions.andersonDarlingSfAt,
  ANDERSON_DARLING_ONE_SAMPLE: functions.andersonDarlingOneSample,
  ANDERSON_DARLING_K_SAMPLE: functions.andersonDarlingKSample,
  KAPLAN_MEIER: functions.kaplanMeier,
  KAPLAN_MEIER_AT: functions.kaplanMeierAt,
  KAPLAN_MEIER_QUANTILE: functions.kaplanMeierQuantile,
  KAPLAN_MEIER_MEAN: functions.kaplanMeierMean,
  KAPLAN_MEIER_INTERVAL: functions.kaplanMeierInterval,
  LOGRANK_TEST: functions.logrankTest,
  GENERALIZED_KENDALL: functions.generalizedKendall,
  RATIO_OF_MEANS: functions.ratioOfMeans,
  RATIO_OF_MEANS_FROM_SUMMARY: functions.ratioOfMeansFromSummary,
  RATIO_OF_MEANS_PAIRED: functions.ratioOfMeansPaired,
  CHI_SQUARE_INDEPENDENCE: functions.chiSquareIndependence,
  EXPECTED_COUNTS: functions.expectedCounts,
  CHI_SQUARE_GOF: functions.chiSquareGof,
  CHI_SQUARE_GOF_UNIFORM: functions.chiSquareGofUniform,
  G_TEST_GOF: functions.gTestGof,
  G_TEST_INDEPENDENCE: functions.gTestIndependence,
  CRAMERS_V: functions.cramersV,
  PHI_COEFFICIENT: functions.phiCoefficient,
  MCNEMAR: functions.mcnemar,
  P_ADJUST: functions.pAdjust,
  REJECT: functions.reject,
  BIN_WIDTH_STURGES: functions.binWidthSturges,
  BIN_WIDTH_SCOTT: functions.binWidthScott,
  BIN_WIDTH_FREEDMAN_DIACONIS: functions.binWidthFreedmanDiaconis,
  BANDWIDTH_SCOTT: functions.bandwidthScott,
  BANDWIDTH_SILVERMAN: functions.bandwidthSilverman,
  KDE_GAUSSIAN: functions.kdeGaussian,
  KDE_GAUSSIAN_CDF: functions.kdeGaussianCdf,
  AUTOCOVARIANCE_BIASED: functions.autocovarianceBiased,
  AUTOCOVARIANCE_UNBIASED: functions.autocovarianceUnbiased,
  AUTOCORRELATION_BIASED: functions.autocorrelationBiased,
  AUTOCORRELATION_UNBIASED: functions.autocorrelationUnbiased,
  LJUNG_BOX: functions.ljungBox,
  LINEAR_FIT: functions.linearFit,
  LINEAR_FIT_WEIGHTED: functions.linearFitWeighted,
  LINEAR_FIT_ORIGIN: functions.linearFitOrigin,
  LINEAR_BAND: functions.linearBand,
  POLY_FIT: functions.polyFit,
  MULTI_FIT: functions.multiFit,
  THEIL_SEN: functions.theilSen,
  HISTOGRAM_COUNTS: functions.histogramCounts,
  HISTOGRAM_DENSITY: functions.histogramDensity,
  HISTOGRAM_EQUAL_COUNTS: functions.histogramEqualCounts,
  HISTOGRAM_EQUAL_DENSITY: functions.histogramEqualDensity,
  HISTOGRAM_WEIGHTED: functions.histogramWeighted,
  HISTOGRAM_WEIGHTED_DENSITY: functions.histogramWeightedDensity,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_descriptive_stats_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes: Record<string, string> = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory(class extends CustomFunctions.Error {
    constructor(code: string, message: string) {
      super(codes[code] ?? CustomFunctions.ErrorCode.invalidValue, message);
    }
  });
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
});
