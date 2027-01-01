import { installForms } from "./number-forms.js";
/** Named access to the allocation-owning statistics module. No I/O is performed here. */
/** @typedef {Readonly<{statistic: number, p_value: number}>} TestResult */
/** @typedef {Readonly<{lower: number, upper: number}>} Interval */
/** @typedef {Readonly<Record<string, number | boolean | string | null | number[] | boolean[]>>} Record_ */
/** @typedef {number | number[] | TestResult | Interval | Record_} Result */
/** @typedef {readonly [readonly [number | bigint, number | bigint], readonly [number | bigint, number | bigint]]} Table */
/** @typedef {number | boolean | readonly number[] | Float32Array | Float64Array | Table} Argument */
/** @typedef {{code: number, set: number, field: string, reason: string, expected?: bigint, found?: bigint, index?: bigint, expected_value?: number, found_value?: number}} Detail */
/** C error kinds; positioned status codes retain the kind in their low byte. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NULL_POINTER: 3, PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100 });
/** Error returned by the core or the wrapper transport. */
export class StatsError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason @param {Detail} [detail] */
  constructor(status, code, input, reason, detail = {code: status, set: 0, field: input, reason}) {
    super(`${code}${input ? ` (${input})` : ""}: ${reason}`);
    this.name = "StatsError";
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.detail = Object.freeze(detail);
  }
}
/** Member, module name, input names, result shape. Numbers are discovered from the module. */
/** @type {Array<[string, string, string[], string[] | "value" | "array" | "counts" | "sums" | "fit"]>} */
const members = [
  ["pearsonTest", "pearson_test", ["x", "y", "alternative"], ["statistic", "p_value"]],
  ["spearmanTest", "spearman_test", ["x", "y", "alternative"], ["statistic", "p_value"]],
  ["pearson", "pearson", ["x", "y"], "value"],
  ["spearman", "spearman", ["x", "y"], "value"],
  ["kendallTauB", "kendall_tau_b", ["x", "y"], "value"],
  ["kendallTauBMerge", "kendall_tau_b_merge", ["x", "y"], "value"],
  ["fisherExact", "fisher_exact", ["table", "alternative"], ["statistic", "p_value"]],
  ["fisherConditionalOddsRatio", "fisher_conditional_odds_ratio", ["table"], "value"],
  ["fisherOddsRatioInterval", "fisher_odds_ratio_interval", ["table", "confidence", "alternative"], ["lower", "upper"]],
  ["mannWhitney", "mann_whitney", ["x", "y", "alternative", "method", "continuity"], ["statistic", "p_value"]],
  ["mean", "mean", ["data"], "value"],
  ["variance", "variance", ["data", "bias"], "value"],
  ["skewness", "skewness", ["data", "bias"], "value"],
  ["kurtosis", "kurtosis", ["data", "bias"], "value"],
  ["weightedMean", "weighted_mean", ["data", "weights"], "value"],
  ["weightedVariance", "weighted_variance", ["data", "weights"], "value"],
  ["weightedVarianceFrequency", "weighted_variance_frequency", ["data", "weights"], "value"],
  ["weightedVarianceReliability", "weighted_variance_reliability", ["data", "weights"], "value"],
  ["sortValues", "sort_values", ["data"], "array"],
  ["median", "median", ["data"], "value"],
  ["rank", "rank", ["data", "method"], "array"],
  ["trimmedMean", "trimmed_mean", ["data", "proportion"], "value"],
  ["winsorizedMean", "winsorized_mean", ["data", "proportion"], "value"],
  ["hodgesLehmann", "hodges_lehmann", ["data"], "value"],
  ["hodgesLehmannShift", "hodges_lehmann_shift", ["x", "y"], "value"],
  ["quantile", "quantile", ["data", "p", "kind"], "value"],
  ["quantileSorted", "quantile_sorted", ["sorted", "p", "kind"], "value"],
  ["iqr", "iqr", ["data", "kind"], "value"],
  ["weightedQuantile", "weighted_quantile", ["data", "weights", "p"], "value"],
  ["weightedQuantileSorted", "weighted_quantile_sorted", ["sorted", "weights", "p"], "value"],
  ["weightedMedian", "weighted_median", ["data", "weights"], "value"],
  ["mad", "mad", ["data"], "value"],
  ["madNormal", "mad_normal", ["data"], "value"],
  ["sn", "sn", ["data"], "value"],
  ["qn", "qn", ["data"], "value"],
  ["wilcoxon", "wilcoxon", ["data", "zero", "alternative", "method", "continuity"], ["statistic", "p_value"]],
  ["binWidthSturges", "bin_width_sturges", ["data"], "value"],
  ["binWidthScott", "bin_width_scott", ["data"], "value"],
  ["binWidthFreedmanDiaconis", "bin_width_freedman_diaconis", ["data"], "value"],
  ["bandwidthScott", "bandwidth_scott", ["data"], "value"],
  ["bandwidthSilverman", "bandwidth_silverman", ["data"], "value"],
  ["kdeGaussian", "kde_gaussian", ["data", "bandwidth", "at"], "value"],
  ["kdeGaussianCdf", "kde_gaussian_cdf", ["data", "bandwidth", "at"], "value"],
  ["autocovarianceBiased", "autocovariance_biased", ["data", "max_lag"], "array"],
  ["autocovarianceUnbiased", "autocovariance_unbiased", ["data", "max_lag"], "array"],
  ["autocorrelationBiased", "autocorrelation_biased", ["data", "max_lag"], "array"],
  ["autocorrelationUnbiased", "autocorrelation_unbiased", ["data", "max_lag"], "array"],
  ["ljungBox", "ljung_box", ["data", "max_lag"], "value"],
  ["linearFit", "linear_fit", ["x", "y"], ["slope", "intercept", "slope_se", "intercept_se", "covariance", "r_squared", "residual_sd", "t_slope", "p_slope", "df"]],
  ["linearFitWeighted", "linear_fit_weighted", ["x", "y", "weights"], ["slope", "intercept", "slope_se", "intercept_se", "covariance", "r_squared", "residual_sd", "t_slope", "p_slope", "df"]],
  ["linearFitOrigin", "linear_fit_origin", ["x", "y"], ["slope", "slope_se", "r_squared", "residual_sd", "t_slope", "p_slope", "df"]],
  ["linearBand", "linear_band", ["x", "y", "at", "level"], ["estimate", "conf_lower", "conf_upper", "pred_lower", "pred_upper"]],
  ["polyFit", "poly_fit", ["x", "y", "degree", "center"], "fit"],
  ["multiFit", "multi_fit", ["design", "y", "columns"], "fit"],
  ["theilSen", "theil_sen", ["x", "y", "level"], ["slope", "intercept", "slope_lower", "slope_upper"]],
  ["histogramCounts", "histogram_counts", ["data", "edges"], "counts"],
  ["histogramDensity", "histogram_density", ["data", "edges"], "array"],
  ["histogramEqualCounts", "histogram_equal_counts", ["data", "lo", "hi", "bins"], "counts"],
  ["histogramEqualDensity", "histogram_equal_density", ["data", "lo", "hi", "bins"], "array"],
  ["histogramWeighted", "histogram_weighted", ["data", "weights", "edges"], "sums"],
  ["histogramWeightedDensity", "histogram_weighted_density", ["data", "weights", "edges"], "array"],
];
/** @param {unknown} v @param {string} name @returns {readonly number[]} */
function list(v, name) {
  if (!Array.isArray(v) && !ArrayBuffer.isView(v)) return bad(`${name} must be an array or typed array`);
  return /** @type {readonly number[]} */ (v);
}
/** Detected flags: booleans or 0 and 1; the length must match the values. @param {unknown} v @param {number} n @param {string} name */
function flags(v, name, n) {
  const a = /** @type {ArrayLike<unknown>} */ (list(v, name));
  if (a.length !== n) return bad(`${name} needs one flag for each value`);
  return Array.from(a, f => (f === true ? 1 : f === false ? 0 : Number(f)));
}
/** @param {number[]} v */ const categorical = v => Object.freeze({statistic: v[0], df: v[1], p_value: v[2], min_expected: v[3]});
/** @param {readonly number[]} a */ const withLength = a => [a.length, ...a];
/** @param {number[]} values @param {string[]} keys */
const record = (values, keys) => Object.freeze(Object.fromEntries(keys.map((k, i) => [k, values[i]])));
/** Members for sample tests and data with upper limits: member, module name, packer, result builder.
 * Codes: method 0 exact, 1 asymptotic; censoring 0 right, 1 left; weight 0 logrank, 1 Gehan. @type {Array<[string, string, (a: any[]) => number[], (v: number[]) => Result]>} */
const extras = [
  ["kolmogorovSf", "kolmogorov_sf", a => [Number(a[0])], v => v[0]],
  ["kuiperSf", "kuiper_sf", a => [Number(a[0])], v => v[0]],
  ["kolmogorovExactSf", "kolmogorov_exact_sf", a => [Number(a[0]), Number(a[1])], v => v[0]],
  ["ksOneSample", "ks_one_sample", a => [...withLength(list(a[0], "cdf_values")), Number(a[1])], v => record(v, ["statistic", "p_value"])],
  ["ksTwoSample", "ks_two_sample", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y")), Number(a[2])], v => record(v, ["statistic", "p_value"])],
  ["kuiperOneSample", "kuiper_one_sample", a => withLength(list(a[0], "cdf_values")), v => record(v, ["statistic", "p_value"])],
  ["kuiperTwoSample", "kuiper_two_sample", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y"))], v => record(v, ["statistic", "p_value"])],
  ["andersonDarlingSf", "anderson_darling_sf", a => [Number(a[0]), Number(a[1])], v => v[0]],
  ["andersonDarlingSfAt", "anderson_darling_sf_at", a => [Number(a[0]), Number(a[1]), Number(a[2])], v => v[0]],
  ["andersonDarlingOneSample", "anderson_darling_one_sample", a => withLength(list(a[0], "cdf_values")), v => record(v, ["statistic", "p_value"])],
  ["andersonDarlingKSample", "anderson_darling_k_sample", a => [...withLength(list(a[1], "sizes")), ...list(a[0], "data")], v => record(v, ["statistic", "mean", "variance", "p_value"])],
  ["kaplanMeier", "kaplan_meier", a => { const x = list(a[0], "values"); return [...withLength(x), ...flags(a[1], "detected", x.length), Number(a[2])]; },
    v => { const k = v[0]; return Object.freeze({steps: k, below_first: v[1], below_first_variance: v[2], values: v.slice(3, 3 + k), cdf: v.slice(3 + k, 3 + 2 * k), variance: v.slice(3 + 2 * k, 3 + 3 * k)}); }],
  ["kaplanMeierAt", "kaplan_meier_at", a => { const x = list(a[1], "steps_values"); return [Number(a[0]), Number(a[3]), x.length, ...x, ...list(a[2], "steps_cdf")]; }, v => v[0]],
  ["kaplanMeierQuantile", "kaplan_meier_quantile", a => { const x = list(a[1], "steps_values"); return [Number(a[0]), Number(a[3]), x.length, ...x, ...list(a[2], "steps_cdf")]; }, v => v[0]],
  ["kaplanMeierMean", "kaplan_meier_mean", a => { const x = list(a[0], "values"); return [...withLength(x), ...flags(a[1], "detected", x.length), Number(a[2])]; },
    v => Object.freeze({mean: v[0], variance: v[1], restricted: v[2] === 1})],
  ["kaplanMeierInterval", "kaplan_meier_interval", a => a.map(Number), v => record(v, ["low", "high"])],
  ["logrankTest", "logrank_test", a => { const x = list(a[0], "x"), y = list(a[2], "y");
    return [...withLength(x), ...flags(a[1], "x_detected", x.length), ...withLength(y), ...flags(a[3], "y_detected", y.length), Number(a[4]), Number(a[5]), Number(a[6])]; }
    , v => record(v, ["score", "variance", "statistic", "p_value"])],
  ["generalizedKendall", "generalized_kendall", a => { const x = list(a[0], "x"), y = list(a[3], "y");
    return [...withLength(x), ...flags(a[1], "x_detected", x.length), ...withLength(y), ...flags(a[4], "y_detected", y.length), Number(a[2]), Number(a[5]), Number(a[6])]; }
    , v => record(v, ["tau", "score", "variance", "statistic", "p_value"])],
  ["ratioOfMeans", "ratio_of_means", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y")), variancesCode(a[2]), Number(a[3])], ratioResult],
  ["ratioOfMeansFromSummary", "ratio_of_means_from_summary", a => [Number(a[0]), Number(a[1]), Number(a[2]), Number(a[3]), Number(a[4]), Number(a[5]), variancesCode(a[6]), Number(a[7])], ratioResult],
  ["ratioOfMeansPaired", "ratio_of_means_paired", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y")), Number(a[2])], ratioResult],
  ["tTestOneSample", "t_test_one_sample", a => [...withLength(list(a[0], "x")), Number(a[1]), Number(a[2])], tResult],
  ["tTestTwoSample", "t_test_two_sample", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y")), variancesCode(a[2]), Number(a[3])], tResult],
  ["tTestPaired", "t_test_paired", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y")), Number(a[2])], tResult],
  ["tTestOneSampleFromSummary", "t_test_one_sample_from_summary", a => a.map(Number), tResult],
  ["tTestTwoSampleFromSummary", "t_test_two_sample_from_summary", a => [Number(a[0]), Number(a[1]), Number(a[2]), Number(a[3]), Number(a[4]), Number(a[5]), variancesCode(a[6]), Number(a[7])], tResult],
  ["cohenD", "cohen_d", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y"))], v => v[0]],
  ["hedgesG", "hedges_g", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y"))], v => v[0]],
  ["anovaOneWay", "anova_one_way", a => groupArgs(a[0]), anovaResult],
  ["anovaOneWayFromSummary", "anova_one_way_from_summary", a => [...withLength(list(a[0], "n")), ...list(a[1], "mean"), ...list(a[2], "sd")], anovaResult],
  ["kruskalWallis", "kruskal_wallis", a => groupArgs(a[0]), v => record(v, ["h", "df", "p_value", "tie_correction"])],
  ["fTestVariances", "f_test_variances", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y"))], v => record(v, ["statistic", "df1", "df2", "p_less", "p_greater", "p_two_sided"])],
  ["levene", "levene", a => [...groupArgs(a[0]), centreCode(a[1]), Number(a[2] ?? 0)], v => record(v, ["statistic", "df1", "df2", "p"])],
  ["brownForsythe", "brown_forsythe", a => groupArgs(a[0]), v => record(v, ["statistic", "df1", "df2", "p"])],
  ["bartlett", "bartlett", a => groupArgs(a[0]), v => record(v, ["statistic", "df", "p"])],
  ["bartlettFromSummary", "bartlett_from_summary", a => [...withLength(list(a[0], "n")), ...list(a[1], "variance")], v => record(v, ["statistic", "df", "p"])],
  ["chiSquareIndependence", "chi_square_independence", a => [Number(a[1]), Number(a[2]), Number(a[3]), ...list(a[0], "table")], v => categorical(v)],
  ["expectedCounts", "expected_counts", a => [Number(a[1]), Number(a[2]), ...list(a[0], "table")], v => v],
  ["chiSquareGof", "chi_square_gof", a => { const o = list(a[0], "observed"); return [...withLength(o), ...list(a[1], "expected"), Number(a[2])]; }, v => categorical(v)],
  ["chiSquareGofUniform", "chi_square_gof_uniform", a => withLength(list(a[0], "observed")), v => categorical(v)],
  ["gTestGof", "g_test_gof", a => { const o = list(a[0], "observed"); return [...withLength(o), ...list(a[1], "expected"), Number(a[2])]; }, v => categorical(v)],
  ["gTestIndependence", "g_test_independence", a => [Number(a[1]), Number(a[2]), ...list(a[0], "table")], v => categorical(v)],
  ["cramersV", "cramers_v", a => [Number(a[1]), Number(a[2]), ...list(a[0], "table")], v => v[0]],
  ["phiCoefficient", "phi_coefficient", a => a.map(Number), v => v[0]],
  ["mcnemar", "mcnemar", a => [Number(a[0]), Number(a[1]), Number(a[2])], v => record(v, ["statistic", "p_value"])],
  ["pAdjust", "p_adjust", a => [...withLength(list(a[0], "p")), Number(a[1])], v => v],
  ["reject", "reject", a => [...withLength(list(a[0], "p")), Number(a[1]), Number(a[2])], v => Object.freeze({count: v[0], rejected: v.slice(1).map(f => f === 1)})],
  ["describeSample", "describe_sample", a => [...withLength(list(a[0], "data")), Number(a[1])], describeResult],
  ["compareTwoGroups", "compare_two_groups", a => [...withLength(list(a[0], "x")), ...withLength(list(a[1], "y")), Number(a[2])], groupsResult],
  ["comparePaired", "compare_paired", a => [...withLength(list(a[0], "before")), ...withLength(list(a[1], "after")), Number(a[2])], pairedResult],
];
/** Variances code: 0 pooled, 1 welch (a name is accepted). @param {unknown} v */
/** The group count, the sizes, then all values. @param {unknown} g @returns {number[]} */
function groupArgs(g) {
  if (!Array.isArray(g)) return bad("groups must be an array of arrays or typed arrays");
  const parts = g.map(x => Array.from(list(x, "groups")));
  return [parts.length, ...parts.map(x => x.length), ...parts.flat()];
}
/** Levene centre: "mean", "median", "trimmed" or the code 0, 1, 2. @param {unknown} c */
function centreCode(c) { return c === "mean" ? 0 : c === "median" ? 1 : c === "trimmed" ? 2 : Number(c); }
/** @param {number[]} v */
function tResult(v) { return record(v, ["statistic", "df", "p_two_sided", "p_less", "p_greater", "estimate", "standard_error", "ci_low", "ci_high"]); }
/** @param {number[]} v */
function anovaResult(v) { return record(v, ["ss_between", "ss_within", "ss_total", "df_between", "df_within", "ms_between", "ms_within", "f", "p_value", "eta_squared", "omega_squared"]); }
/** An absent value comes as NaN from the module; the record shows it as null. @param {number} x */
const orNull = x => (Number.isNaN(x) ? null : x);
/** @param {number[]} v */
function describeResult(v) {
  return Object.freeze({...record(v.slice(0, 13), ["count", "mean", "variance", "std_dev", "std_error", "mean_low", "mean_high", "smallest", "q1", "median", "q3", "largest", "iqr"]),
    skewness: orNull(v[13]), kurtosis: orNull(v[14])});
}
/** @param {number[]} v */
function groupsResult(v) { return record(v, ["count_x", "count_y", "mean_x", "mean_y", "difference", "t", "df", "p_two_sided", "difference_low", "difference_high", "cohen_d", "hedges_g", "g_low", "g_high"]); }
/** @param {number[]} v */
function pairedResult(v) { return record(v, ["count", "mean_difference", "sd_difference", "t", "df", "p_two_sided", "difference_low", "difference_high", "effect_dz", "dz_low", "dz_high"]); }
/** @param {unknown} v */
const variancesCode = v => (v === "pooled" ? 0 : v === "welch" ? 1 : Number(v));
/** Kind names of the ratio result, in the order of the module's kind codes. */
const RATIO_KINDS = Object.freeze(["bounded", "outside", "at_most", "at_least", "unlimited"]);
/** A limit that does not exist is null, never a number; `kind` names which limits exist.
 * @param {number[]} v [ratio, df, t, kind code, a, b] */
function ratioResult(v) {
  const kind = RATIO_KINDS[v[3]];
  const some = /** @param {number} x */ x => (Number.isNaN(x) ? null : x);
  const bounded = kind === "bounded";
  return Object.freeze({ratio: v[0], df: v[1], t_quantile: v[2], kind, status: kind,
    lower: kind === "bounded" || kind === "at_least" ? some(v[4]) : null,
    upper: kind === "bounded" || kind === "at_most" ? some(v[5]) : null,
    up_to: kind === "outside" ? some(v[4]) : null, from: kind === "outside" ? some(v[5]) : null,
    has_lower: bounded || kind === "at_least", has_upper: bounded || kind === "at_most"});
}
/** @param {string} reason @returns {never} */
function bad(reason) { throw new StatsError(STATUS.BAD_CALL, "bad_call", "", reason); }
/** File name of the module that wasm/build-npm.sh puts next to this file. */
const WASM_FILE = "stats.wasm";
/** Read the packaged module: node:fs in Node, fetch in a browser. The specifiers are variables so the
 * type check needs no Node types. @returns {Promise<ArrayBuffer | ArrayBufferView>} */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  const proc = /** @type {any} */ (globalThis).process;
  if (proc?.versions?.node) {
    const fsName = "node:fs/promises", urlName = "node:url";
    const fs = /** @type {any} */ (await import(fsName));
    const nodeUrl = /** @type {any} */ (await import(urlName));
    return /** @type {ArrayBufferView} */ (await fs.readFile(nodeUrl.fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) return bad(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}
/** Instantiate supplied bytes or a compiled module (no imports); with no argument, the packaged stats.wasm. */
/** @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source] */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source)
    : /** @type {WebAssembly.WebAssemblyInstantiatedSource} */ (
      /** @type {unknown} */ (await WebAssembly.instantiate(/** @type {BufferSource} */ (source)))).instance;
  /** @type {{memory: WebAssembly.Memory, rm_stats_wasm_args(n: number): number,
   * rm_stats_wasm_call(n: number): number, rm_stats_wasm_call_f32(n: number): number,
   * rm_stats_wasm_result_ptr(): number, rm_stats_wasm_result_len(): number,
   * rm_stats_wasm_error_ptr(): number, rm_stats_wasm_function_count(): number,
   * rm_stats_wasm_function_name(n: number): number, rm_stats_wasm_status_name(n: number): number,
   * rm_stats_wasm_version(): number}} */
  const abi = /** @type {any} */ (instance.exports);
  const decoder = new TextDecoder();
  /** @param {number} ptr @param {number} [limit] */
  function text(ptr, limit = Infinity) {
    ptr >>>= 0;
    const bytes = new Uint8Array(abi.memory.buffer);
    let end = ptr;
    while (end < bytes.length && end - ptr < limit && bytes[end] !== 0) end++;
    return decoder.decode(bytes.subarray(ptr, end));
  }
  const functionNames = Object.freeze(Array.from({length: abi.rm_stats_wasm_function_count()},
    (_, i) => text(abi.rm_stats_wasm_function_name(i))));
  /** @param {number} status @returns {never} */
  function fail(status) {
    const ptr = abi.rm_stats_wasm_error_ptr() >>> 0;
    const view = new DataView(abi.memory.buffer);
    const set = view.getUint32(ptr + 4, true);
    /** @type {Detail} */
    const detail = {code: view.getInt32(ptr, true), set,
      field: text(ptr + 48, 32), reason: text(ptr + 80, 128)};
    if (set & 1) detail.expected = view.getBigUint64(ptr + 8, true);
    if (set & 2) detail.found = view.getBigUint64(ptr + 16, true);
    if (set & 4) detail.index = view.getBigUint64(ptr + 24, true);
    if (set & 8) detail.expected_value = view.getFloat64(ptr + 32, true);
    if (set & 16) detail.found_value = view.getFloat64(ptr + 40, true);
    const code = text(abi.rm_stats_wasm_status_name(status));
    throw new StatsError(status, code, detail.field, detail.reason, detail);
  }
  /** @param {(n: number) => number} invoke */
  function precision(invoke) {
    /** @param {string} name @param {ArrayLike<number | bigint>} args @returns {Result} */
    function call(name, args) {
      const number = functionNames.indexOf(name);
      if (number < 0) return bad(`unknown function: ${name}`);
      if (!Number.isInteger(args.length) || args.length < 0 || args.length > 16777216) return bad("invalid argument count");
      const ptr = abi.rm_stats_wasm_args(args.length) >>> 0;
      const view = new DataView(abi.memory.buffer);
      for (let i = 0; i < args.length; i++) {
        const value = args[i];
        if (typeof value === "bigint") {
          if (value < 0n || value > 0xffffffffffffffffn) return bad("count is outside u64");
          view.setBigUint64(ptr + i * 8, value, true);
        } else view.setFloat64(ptr + i * 8, value, true);
      }
      const status = invoke(number);
      if (status !== STATUS.OK) return fail(status);
      const resultPtr = abi.rm_stats_wasm_result_ptr() >>> 0;
      const length = abi.rm_stats_wasm_result_len();
      const resultView = new DataView(abi.memory.buffer);
      const values = Array.from({length}, (_, i) => resultView.getFloat64(resultPtr + i * 8, true));
      const custom = extras.find(row => row[1] === name);
      if (custom) return custom[3](values);
      const shape = members.find(row => row[1] === name)?.[3] ?? "array";
      if (shape === "value") return values[0];
      if (shape === "array") return values;
      if (shape === "counts") return Object.freeze({counts: values.slice(0, -1), inside: values[values.length - 1]});
      if (shape === "sums") return Object.freeze({sums: values.slice(0, -1), total: values[values.length - 1]});
      if (shape === "fit") {
        const p = (length - 3) / 2;
        return Object.freeze({coef: values.slice(0, p), se: values.slice(p, 2 * p),
          r_squared: values[2 * p], residual_sd: values[2 * p + 1], df: values[2 * p + 2]});
      }
      return /** @type {TestResult | Interval} */ (Object.freeze(Object.fromEntries(shape.map((key, i) => [key, values[i]]))));
    }
    /** @type {{call: typeof call} & Record<string, (...args: any[]) => Result>} */
    const functions = {call};
    for (const [member, name, names] of members) {
      /** @param {Argument[]} args */
      functions[member] = (...args) => {
        if (args.length !== names.length) return bad(`${member} needs ${names.length} arguments`);
        /** @type {(number | bigint)[]} */
        const packed = [];
        const slices = names.filter(n => ["x", "y", "data", "sorted", "weights", "edges", "design"].includes(n));
        for (let i = 0; i < names.length; i++) {
          const value = args[i];
          if (names[i] === "table") {
            const table = /** @type {Table} */ (value);
            if (!Array.isArray(table) || table.length !== 2 || table.some(row => !Array.isArray(row) || row.length !== 2)) return bad("table needs two rows of two counts");
            for (const row of table) for (const count of row) {
              if (typeof count === "number" && (!Number.isSafeInteger(count) || count < 0)) return bad("use a nonnegative safe integer or bigint count");
              packed.push(BigInt(count));
            }
          } else if (slices.includes(names[i])) {
            const slice = /** @type {readonly number[]} */ (value);
            if (!Array.isArray(slice) && !ArrayBuffer.isView(slice)) return bad(`${names[i]} must be an array or typed array`);
            if (slices.length >= 2 && names[i] !== slices[slices.length - 1]) packed.push(slice.length);
            for (const item of slice) packed.push(item);
          } else packed.push(Number(value));
        }
        return call(name, packed);
      };
    }
    for (const [member, name, pack] of extras) {
      /** @param {any[]} args */
      functions[member] = (...args) => call(name, pack(args));
    }
    return functions;
  }
  const f64 = precision(abi.rm_stats_wasm_call);
  const f32 = precision(abi.rm_stats_wasm_call_f32);
  installForms(f64, {...f64}, {...f32}, bad);
  installForms(f32, {...f64}, {...f32}, bad);
  return {version: text(abi.rm_stats_wasm_version()), exports: instance.exports, functionNames,
    f64: Object.freeze(f64), f32: Object.freeze(f32)};
}
