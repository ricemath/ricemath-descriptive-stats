# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: numbered module ABI | Implemented |
| 2: JavaScript wrapper | done |
| 3: gate replay and type checks | done |
| 4: wrapper guide and example | done |

## Install from npm

Run this command in your project:

```sh
npm install @ricemath/stats
```

You must have Node 22 or later. The package page is
[@ricemath/stats on npm](https://www.npmjs.com/package/@ricemath/stats).
The sections below tell you how to build from source.

## Build

The owner installs the target once: `rustup target add wasm32-unknown-unknown`. Then run, at the repository root:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-descriptive-stats-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm`.

## Use from Node

Read the file, pass the bytes to `load` from `wasm/js/stats.js`, and call a member of `f64` or `f32`:

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/stats.js";
const m = await load(await readFile("target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm"));
console.log(m.f64.mean([1, 2, 3]));
```

## npm package

`wasm/js/` is the npm package `@ricemath/stats`. `wasm/build-npm.sh` builds the module and copies it as
`wasm/js/stats.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` (these copies are git-ignored).
`load()` with no argument loads that packaged `stats.wasm`: in Node with `node:fs/promises`, in a browser
with `fetch`. `load(bytes)` works as before.

```sh
npm install @ricemath/stats
```

`node --test wasm/tests/package.mjs` packs the package with `npm pack`, installs the tarball offline into a
temporary folder and checks `load()` and `load(bytes)` against a recorded row of the fixture results. The
workflow `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted publishing (OIDC, no token).

## Rules

- Use one module instance per thread. Calls on one instance are synchronous.
- The module requires no imports: pass an empty import list.
- The `f32` members compute in single precision and round each result to f32.
- The module accepts at most 16777216 argument slots; more is a bad call (status 100).
- A panic inside the module is a `WebAssembly.RuntimeError`, not a `StatsError`.
## Module ABI
Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-descriptive-stats-wasm`. The module requires no imports. It exports linear memory and the functions below; linking the C library also retains its C exports. All addresses and counts are u32; status is i32. Argument and result slots are f64.
`rm_stats_wasm_args(count) -> address` allocates arguments (zero above 16777216).
`rm_stats_wasm_call(function) -> status` computes in f64; `rm_stats_wasm_call_f32(function) -> status` computes in f32.
`rm_stats_wasm_result_ptr() -> address`, `rm_stats_wasm_result_len() -> count`, and `rm_stats_wasm_error_ptr() -> address` expose buffers.
`rm_stats_wasm_function_count() -> 82` returns the count (numbers 0 to 47 follow the C exports; numbers 48 to 60 are appended in C export order; numbers 61 to 81 exist only in this module). `rm_stats_wasm_function_name(function) -> address` (zero if unknown), `rm_stats_wasm_status_name(status) -> address`, and `rm_stats_wasm_version() -> address` return static NUL-terminated strings.
Call order: allocate arguments, refresh the memory view, write argument slots, call a precision entry point, then read status and results or detail. Refresh views after any call that can grow memory. Buffers belong to the module and may be reallocated on the next allocation or call. Calls on one instance are synchronous; consume the result before another call. Failure clears the result list. Status zero clears the entire error record.
Inputs follow Rust parameter order, omitting scratch, order and output buffers. A single slice consumes the remaining slots before trailing scalars. For two slices, encode `length(first), first..., second..., trailing scalars...`. Scalar options use the zero-based C codes in [the C API](c-api.md). Scratch is allocated internally; an unrepresentable workspace or failed reservation is a bad call. Each table count is a u64 bit pattern in an f64 slot, including small integers: use a DataView or BigUint64Array to write bits, rather than numeric conversion. The f32 call preserves table bits and length/option metadata. Results are widened exactly to f64; records follow core field order. Sorting returns sorted values; ranking returns ranks in input order.
Status is zero, the full C error code (including the C parameter position), or 100 (`bad_call`). Wrong fixed counts, missing options, invalid slice lengths, unknown function numbers and argument lists above 16777216 slots are bad calls. Invalid options are C invalid-input errors. An empty statistical slice reaches core validation. A failed oversized allocation returns zero.
The error record is the C library's `RmStatsErrorDetail`, in little-endian memory:

| Offset | Field | Encoding |
|---|---|---|
| 0 | code | i32 |
| 4 | set | u32 presence bits |
| 8, 16, 24 | expected, found, index | u64 |
| 32, 40 | expected_value, found_value | f64 |
| 48 | field | 32 bytes, NUL-terminated UTF-8 |
| 80 | reason | 128 bytes, NUL-terminated UTF-8 |
Total size: 208 bytes, alignment: 8. Presence bits and truncation rules match the C API. Integer fields use BigInt in the wrapper, preserving values wider than 53 bits.

| Number | Function | Argument list | Result list |
|---|---|---|---|
| 0 | `pearson_test` | length(x), x..., y..., alternative | statistic, p_value |
| 1 | `spearman_test` | length(x), x..., y..., alternative | statistic, p_value |
| 2 | `pearson` | length(x), x..., y... | value |
| 3 | `spearman` | length(x), x..., y... | value |
| 4 | `kendall_tau_b` | length(x), x..., y... | value |
| 5 | `kendall_tau_b_merge` | length(x), x..., y... | value |
| 6 | `fisher_exact` | table, alternative | statistic, p_value |
| 7 | `fisher_conditional_odds_ratio` | table | value |
| 8 | `fisher_odds_ratio_interval` | table, confidence, alternative | lower, upper |
| 9 | `mann_whitney` | length(x), x..., y..., alternative, method, continuity | statistic, p_value |
| 10 | `mean` | data... | value |
| 11 | `variance` | data..., bias | value |
| 12 | `skewness` | data..., bias | value |
| 13 | `kurtosis` | data..., bias | value |
| 14 | `weighted_mean` | length(data), data..., weights... | value |
| 15 | `weighted_variance` | length(data), data..., weights... | value |
| 16 | `weighted_variance_frequency` | length(data), data..., weights... | value |
| 17 | `weighted_variance_reliability` | length(data), data..., weights... | value |
| 18 | `sort_values` | data... | sorted values... |
| 19 | `median` | data... | value |
| 20 | `rank` | data..., method | ranks... |
| 21 | `trimmed_mean` | data..., proportion | value |
| 22 | `winsorized_mean` | data..., proportion | value |
| 23 | `hodges_lehmann` | data... | value |
| 24 | `hodges_lehmann_shift` | length(x), x..., y... | value |
| 25 | `quantile` | data..., p, kind | value |
| 26 | `quantile_sorted` | sorted..., p, kind | value |
| 27 | `iqr` | data..., kind | value |
| 28 | `weighted_quantile` | length(data), data..., weights..., p | value |
| 29 | `weighted_quantile_sorted` | length(sorted), sorted..., weights..., p | value |
| 30 | `weighted_median` | length(data), data..., weights... | value |
| 31 | `mad` | data... | value |
| 32 | `mad_normal` | data... | value |
| 33 | `sn` | data... | value |
| 34 | `qn` | data... | value |
| 35 | `wilcoxon` | data..., zero, alternative, method, continuity | statistic, p_value |
| 36 | `bin_width_sturges` | data... | value |
| 37 | `bin_width_scott` | data... | value |
| 38 | `bin_width_freedman_diaconis` | data... | value |
| 39 | `bandwidth_scott` | data... | value |
| 40 | `bandwidth_silverman` | data... | value |
| 41 | `kde_gaussian` | data..., bandwidth, at | value |
| 42 | `kde_gaussian_cdf` | data..., bandwidth, at | value |
| 43 | `autocovariance_biased` | data..., max_lag | array of max_lag + 1 values |
| 44 | `autocovariance_unbiased` | data..., max_lag | array of max_lag + 1 values |
| 45 | `autocorrelation_biased` | data..., max_lag | array of max_lag + 1 values |
| 46 | `autocorrelation_unbiased` | data..., max_lag | array of max_lag + 1 values |
| 47 | `ljung_box` | data..., max_lag | value |
| 48 | `linear_fit` | length(x), x..., y... | slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df |
| 49 | `linear_fit_weighted` | length(x), x..., length(y), y..., weights... | the 10 values of `linear_fit` |
| 50 | `linear_fit_origin` | length(x), x..., y... | slope, slope_se, r_squared, residual_sd, t_slope, p_slope, df |
| 51 | `linear_band` | length(x), x..., y..., at, level | estimate, conf_lower, conf_upper, pred_lower, pred_upper |
| 52 | `poly_fit` | length(x), x..., y..., degree, center | degree + 1 coefficients, degree + 1 errors, r_squared, residual_sd, df |
| 53 | `multi_fit` | length(design), design..., y..., columns | columns coefficients, columns errors, r_squared, residual_sd, df |
| 54 | `theil_sen` | length(x), x..., y..., level | slope, intercept, slope_lower, slope_upper |
| 55 | `histogram_counts` | length(data), data..., edges... | one count per bin, then inside |
| 56 | `histogram_density` | length(data), data..., edges... | one density per bin |
| 57 | `histogram_equal_counts` | data..., lo, hi, bins | one count per bin, then inside |
| 58 | `histogram_equal_density` | data..., lo, hi, bins | one density per bin |
| 59 | `histogram_weighted` | length(data), data..., length(weights), weights..., edges... | one sum per bin, then total |
| 60 | `histogram_weighted_density` | length(data), data..., length(weights), weights..., edges... | one density per bin |

## JavaScript wrapper

`wasm/js/stats.js` is an ES module for Node 22 and browsers. It exports frozen
`STATUS` (the C kinds plus `BAD_CALL: 100`), `StatsError`, and asynchronous `load`.
`load(source)` accepts an ArrayBuffer, a typed array (including a byte subview),
or a compiled WebAssembly.Module. It performs no I/O and returns exactly
`version`, raw `exports`, frozen `functionNames`, `f64`, and `f32`.
Both precision objects have the same members. Inputs are copied; sorting leaves
caller arrays unchanged. Float32Array and Float64Array inputs are accepted.

`call(name, args)` takes a module function name and ABI-packed arguments from the
table above. Function numbers are discovered through `functionNames`. For Fisher
counts, pass bigint slots to preserve their u64 bits; named members accept a
nested 2-by-2 `table` of nonnegative safe integers or bigint counts. Other options
use the zero-based codes above; continuity accepts a boolean or its numeric code.
Each named member uses the following argument order (scratch is module-owned):

| Member | Arguments |
|---|---|
| `pearsonTest` | x, y, alternative |
| `spearmanTest` | x, y, alternative |
| `pearson` | x, y |
| `spearman` | x, y |
| `kendallTauB` | x, y |
| `kendallTauBMerge` | x, y |
| `fisherExact` | table, alternative |
| `fisherConditionalOddsRatio` | table |
| `fisherOddsRatioInterval` | table, confidence, alternative |
| `mannWhitney` | x, y, alternative, method, continuity |
| `ratioOfMeans` | x, y, variances, confidence |
| `ratioOfMeansFromSummary` | mean1, sd1, n1, mean2, sd2, n2, variances, confidence |
| `ratioOfMeansPaired` | x, y, confidence |
| `mean` | data |
| `variance` | data, bias |
| `skewness` | data, bias |
| `kurtosis` | data, bias |
| `weightedMean` | data, weights |
| `weightedVariance` | data, weights |
| `weightedVarianceFrequency` | data, weights |
| `weightedVarianceReliability` | data, weights |
| `sortValues` | data |
| `median` | data |
| `rank` | data, method |
| `trimmedMean` | data, proportion |
| `winsorizedMean` | data, proportion |
| `hodgesLehmann` | data |
| `hodgesLehmannShift` | x, y |
| `quantile` | data, p, kind |
| `quantileSorted` | sorted, p, kind |
| `iqr` | data, kind |
| `weightedQuantile` | data, weights, p |
| `weightedQuantileSorted` | sorted, weights, p |
| `weightedMedian` | data, weights |
| `mad` | data |
| `madNormal` | data |
| `sn` | data |
| `qn` | data |
| `wilcoxon` | data, zero, alternative, method, continuity |
| `kolmogorovSf` | x |
| `kuiperSf` | x |
| `kolmogorovExactSf` | n, d |
| `ksOneSample` | cdfValues, method |
| `ksTwoSample` | x, y, method |
| `kuiperOneSample` | cdfValues |
| `kuiperTwoSample` | x, y |
| `andersonDarlingSf` | x, copies |
| `andersonDarlingSfAt` | x, copies, c |
| `andersonDarlingOneSample` | cdfValues |
| `andersonDarlingKSample` | data, sizes |
| `kaplanMeier` | values, detected, censoring |
| `kaplanMeierAt` | t, stepsValues, stepsCdf, belowFirst |
| `kaplanMeierQuantile` | p, stepsValues, stepsCdf, belowFirst |
| `kaplanMeierMean` | values, detected, censoring |
| `kaplanMeierInterval` | cdf, variance, censoring, level |
| `logrankTest` | x, xDetected, y, yDetected, censoring, weight, alternative |
| `generalizedKendall` | x, xDetected, xCensoring, y, yDetected, yCensoring, alternative |
| `binWidthSturges` | data |
| `binWidthScott` | data |
| `binWidthFreedmanDiaconis` | data |
| `bandwidthScott` | data |
| `bandwidthSilverman` | data |
| `kdeGaussian` | data, bandwidth, at |
| `kdeGaussianCdf` | data, bandwidth, at |
| `autocovarianceBiased` | data, max_lag |
| `autocovarianceUnbiased` | data, max_lag |
| `autocorrelationBiased` | data, max_lag |
| `autocorrelationUnbiased` | data, max_lag |
| `ljungBox` | data, max_lag |
| `linearFit` | x, y |
| `linearFitWeighted` | x, y, weights |
| `linearFitOrigin` | x, y |
| `linearBand` | x, y, at, level |
| `polyFit` | x, y, degree, center |
| `multiFit` | design, y, columns |
| `theilSen` | x, y, level |
| `histogramCounts` | data, edges |
| `histogramDensity` | data, edges |
| `histogramEqualCounts` | data, lo, hi, bins |
| `histogramEqualDensity` | data, lo, hi, bins |
| `histogramWeighted` | data, weights, edges |
| `histogramWeightedDensity` | data, weights, edges |

The 18 members from `kolmogorovSf` to `generalizedKendall` (numbers 61 to 78) cover two-sample tests and statistics for data with upper limits.
They take whole-number codes (method 0 exact and 1 asymptotic; censoring 0 right and 1 left; weight 0 log-rank
and 1 Gehan; alternative as above). The member packs its slices with their lengths; `call` takes the packed
slots: `kaplan_meier` is `n, values, detected, censoring`; `ks_two_sample` is `n, x, m, y, method`. Their
results are frozen records, for example `{steps, below_first, below_first_variance, values, cdf, variance}`.
The Rust test `more::tests` and `wasm/tests/sample-tests.mjs` compare them with `tests/fixtures/ecdf_tests.tsv`
and `tests/fixtures/censored.tsv`.

Scalar results are numbers; sorting and ranking return independent number arrays.
Test results are frozen `{statistic, p_value}` objects; intervals are frozen
`{lower, upper}` objects. Line fits, bands and Theil-Sen results are frozen objects of named numbers;
`polyFit` and `multiFit` give `{coef, se, r_squared, residual_sd, df}`; the counting histograms give
`{counts, inside}` and the weighted histogram `{sums, total}`; the density functions give an array.
For these functions every slice but the last is led by its length in the packed call. Every result value comes from the module. Views are
refreshed after exports, including calls that grow memory.
`StatsError` has full numeric `status`, string kind name `code`, `input` from the
C detail field, and `reason`. Its frozen `detail` preserves `code`, `set`, `field`,
`reason`, and only the numeric fields whose presence bits are set (u64 as bigint).
Unknown names throw `StatsError` with status 100 before any module call.
The handwritten `stats.d.ts` exports these types and the `Functions` interface;
the package has no dependencies or scripts.

```js
import { readFile } from "node:fs/promises";
import { load } from "./wasm/js/stats.js";
const m = await load(await readFile("target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm"));
console.log(m.version, m.f64.mean([1, 2, 3]), m.f32.median([3, 1, 2]));
// 0.1.2 2 2
```

Wrapper checks (run at the repository root after the build above; under a minute):

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {load, StatsError} from './wasm/js/stats.js';
const bytes = readFileSync('target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm');
const m = await load(bytes), x = [1.25, 2.5, 4.75, 8.125], y = [1, 3, 6, 7];
const cases = {
  pearson_test: [x,y,2], spearman_test: [x,y,2], pearson: [x,y], spearman: [x,y],
  kendall_tau_b: [x,y], kendall_tau_b_merge: [x,y],
  fisher_exact: [[[1n,2n],[3n,4n]],2], fisher_conditional_odds_ratio: [[[1n,2n],[3n,4n]]],
  fisher_odds_ratio_interval: [[[1n,2n],[3n,4n]],.9,0], mann_whitney: [x,y,2,1,1],
  mean: [x], variance: [x,1], skewness: [x,1], kurtosis: [x,1],
  weighted_mean: [x,y], weighted_variance: [x,y], weighted_variance_frequency: [x,y],
  weighted_variance_reliability: [x,y], sort_values: [[...x].reverse()], median: [x], rank: [x,3],
  trimmed_mean: [x,.2], winsorized_mean: [x,.2], hodges_lehmann: [x], hodges_lehmann_shift: [x,y],
  quantile: [x,.4,6], quantile_sorted: [x,.4,6], iqr: [x,6], weighted_quantile: [x,y,.4],
  weighted_quantile_sorted: [x,y,.4], weighted_median: [x,y], mad: [x], mad_normal: [x],
  sn: [x], qn: [x], wilcoxon: [x,1,2,1,1],
  bin_width_sturges: [x], bin_width_scott: [x], bin_width_freedman_diaconis: [x],
  bandwidth_scott: [x], bandwidth_silverman: [x], kde_gaussian: [x,1.5,3], kde_gaussian_cdf: [x,1.5,3],
  autocovariance_biased: [x,2], autocovariance_unbiased: [x,2], autocorrelation_biased: [x,2],
  autocorrelation_unbiased: [x,2], ljung_box: [x,2],
  linear_fit: [x,y], linear_fit_weighted: [x,y,[...y]], linear_fit_origin: [x,y], linear_band: [x,y,3,.9],
  poly_fit: [x,y,1,0], multi_fit: [[1,1.25,1,2.5,1,4.75,1,8.125],y,2], theil_sen: [x,y,.9],
  histogram_counts: [x,[0,3,9]], histogram_density: [x,[0,3,9]], histogram_equal_counts: [x,0,9,3],
  histogram_equal_density: [x,0,9,3], histogram_weighted: [x,y,[0,3,9]], histogram_weighted_density: [x,y,[0,3,9]],
};
assert.deepEqual(Object.keys(m).sort(), ['exports','f32','f64','functionNames','version']);
assert.deepEqual([...m.functionNames].sort(), Object.keys(cases).sort());
for (const [precision, invoke] of [[m.f64,'rm_stats_wasm_call'],[m.f32,'rm_stats_wasm_call_f32']]) {
  for (const [name,args] of Object.entries(cases)) {
    const member = name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
    const actual = precision[member](...args);
    const packed = name.startsWith('fisher_') ? [...args[0].flat(), ...args.slice(1)]
      : args.flatMap((a, i, all) => !Array.isArray(a) ? [a] : all.findLast(Array.isArray) === a || all.filter(Array.isArray).length < 2 ? a : [a.length, ...a]);
    const e = m.exports, ptr = e.rm_stats_wasm_args(packed.length), view = new DataView(e.memory.buffer);
    packed.forEach((v,i) => typeof v === 'bigint' ? view.setBigUint64(ptr+8*i,v,true) : view.setFloat64(ptr+8*i,v,true));
    assert.equal(e[invoke](m.functionNames.indexOf(name)), 0);
    const rp = e.rm_stats_wasm_result_ptr(), len = e.rm_stats_wasm_result_len(), rv = new DataView(e.memory.buffer);
    const expected = Array.from({length:len}, (_,i) => rv.getFloat64(rp+8*i,true));
    assert.deepEqual([actual].flat(Infinity).flatMap(v => typeof v === 'object' ? Object.values(v).flat() : v), expected);
    if (typeof actual === 'object' && !Array.isArray(actual)) assert(Object.isFrozen(actual));
  }
  assert.throws(() => precision.mean([NaN]), e => e instanceof StatsError && e.status === 257 && e.code === 'invalid_input' && e.input === 'data' && !!e.reason);
  precision.mean([7]);
  assert.throws(() => precision.call('unknown', []), e => e instanceof StatsError && e.status === 100);
  assert.equal(m.exports.rm_stats_wasm_result_len(), 1);
  assert.throws(() => precision.call('variance', []), e => e instanceof StatsError && e.status === 100);
}
const dts = readFileSync('wasm/js/stats.d.ts', 'utf8').split('export interface Functions {')[1].split('\n}')[0];
assert.deepEqual([...dts.matchAll(/^  (\w+)\(/gm)].map(x => x[1]).sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f64), Object.keys(m.f32));
const before = m.exports.memory.buffer;
assert.equal(m.f64.mean(new Float64Array(200000).fill(2)), 2);
assert.notEqual(m.exports.memory.buffer, before);
m.exports.memory.grow(1);
assert.equal(m.f32.mean(new Float32Array([1,2,3])), 2);
const padded = new Uint8Array(bytes.length+16); padded.set(bytes,8);
for (const source of [padded.subarray(8,-8), bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength), await WebAssembly.compile(bytes)]) {
  assert.equal((await load(source)).f64.mean([3]), 3);
}
console.log('PASS: 122 member calls, errors, declaration parity, memory growth, load sources');
JS
```

## Ratio of means

`ratioOfMeans`, `ratioOfMeansFromSummary` and `ratioOfMeansPaired` give honest limits for mean(x) / mean(y). `variances` is `"pooled"`, `"welch"` or a number code. The result is an object with `ratio`, `df`, `t_quantile`, `kind`, `status`, `lower`, `upper`, `up_to`, `from`, `has_lower` and `has_upper`. `kind` and `status` are `bounded`, `outside`, `at_most`, `at_least` or `unlimited`. A limit that does not exist is `null`, never a number. The module ABI returns NaN for it; the wrapper turns NaN into `null`. See the [guide](guide/ratio-of-means.md).

## Running statistics

`wasm/js/streaming.js` (the path `@ricemath/stats/streaming`) has four classes for values that arrive one at a time: `RunningMoments`, `RunningWeighted`, `RunningCovariance` and `ExponentialMoments(alpha)`. They are plain JavaScript and call no WebAssembly function: a state is held in the class, not in the module. Each has `push` (`push(x, y)` for the covariance, `push(x, w)` for the weighted class), `count`, getters and `reset`. `RunningMoments` has `pushSlice`, `merge`, `mean`, `variance`, `variancePopulation`, `standardDeviation`, `standardError`, `skewness(corrected)`, `kurtosis(corrected)`, `min` and `max`. `RunningWeighted` has `merge`, `sumOfWeights`, `mean` and `variance`. `RunningCovariance` has `merge`, `covariance`, `correlation`, `slope` and `intercept`. `ExponentialMoments` has `mean`, `variance` and `standardDeviation`.

`RunningHistogram(edges)` counts values in fixed bins (finite, strictly increasing edges, at least two). `QuantileSketch(relativeError, minAbs, bins)` keeps percentiles of data that is too large for memory with a stated relative error (`relativeError` in (0, 1), `minAbs` above 0, `bins` at least 1 for each sign). Both are plain JavaScript like the classes above. Both have `push`, `pushSlice` (one call takes the whole typed array and checks every value first), `pushSliceSkipping` (skips NaN and infinity, returns how many it skipped), `merge`, `count` and `reset`. The histogram also has `below`, `above`, `counts`, `density` and `quantileBins(q)`. The sketch also has `quantile(q)` (an object with `value` and `boundHolds`), `relativeError`, `coveredRange` and `outsideCount`. A merge of parts equals one pass (the example below). A bad parameter throws a `StatsError` (`InvalidInput`) with the input name of the Rust type. `wasm/tests/streaming_quantiles.mjs` checks the sketch against exact quantiles with the error bound of the Rust test.

```js
import { QuantileSketch } from "@ricemath/stats/streaming";
const data = Float64Array.from({ length: 100 }, (_, i) => i + 1);
const make = () => new QuantileSketch(0.01, 1, 512);
const whole = make(), left = make(), right = make();
whole.pushSlice(data);
left.pushSlice(data.subarray(0, 40));
right.pushSlice(data.subarray(40));
left.merge(right);
const a = whole.quantile(0.5), b = left.quantile(0.5);
console.log(left.count(), a.boundHolds, a.value === b.value);
```

<!-- expected output of the running quantile example -->
```text
100 true true
```

Units: a mean, minimum, maximum and standard deviation are in the unit of the data; a variance is in the unit squared; a skewness, a kurtosis and a correlation have no unit. Every error is thrown as a `StatsError` (`InvalidInput` for a value that is not finite or too few values, `NoValue` for zero spread). A failed `push` leaves the state as it was. `wasm/tests/streaming.mjs` replays `tests/data/streaming.tsv` with the tolerance of the Rust test.

```js
import { RunningMoments } from "@ricemath/stats/streaming";
const m = new RunningMoments();
m.pushSlice([1, 2, 4]);
console.log(m.count(), m.mean().toFixed(4), m.variance().toFixed(4));
```

<!-- expected output of the running statistics example -->
```text
3 2.3333 2.3333
```

## Tests and proof of equal bits

The gate builds the module when Node and `wasm32-unknown-unknown` are installed.
`wasm/tests/check-types.mjs` checks the JavaScript value exports, declaration
members, and private dependency-free package. `wasm/examples/fixture_results.rs`
replays the fixture inputs natively and writes `R` records followed by `END`.
`wasm/tests/replay.mjs` replays those records under Node, checking status, error
field, and every result bit, including NaN bits. It also checks function coverage,
row counts, absent module imports, and three named members against packed calls.
The shared native/WebAssembly boundary writes a canonical positive quiet NaN for
any successful NaN result; the replay comparator never normalizes result bits.
Exact Mann–Whitney counts convert directly from bounded integer halves, so a
32-bit address space does not reduce the statistical count limit.

Run `nice -n 10 tools/gate.sh`. Without Node or the target, the WebAssembly steps
print `SKIPPED:`; the remaining gate checks still run.

## Example

`wasm/js/example.mjs` takes the path of the `.wasm` file. The gate runs it and compares its output with the block below.

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->
```text
version: "0.1.2"
mean: 5.125
median f32: 4.75
pearson: 0.9610252410055729
mannWhitney: {"statistic":12,"p_value":0.5827341886445356}
fisherExact: {"statistic":0.6666666666666666,"p_value":0.8333333333333334}
ksTwoSample: {"statistic":0.2,"p_value":1}
logrankTest: {"score":0.37777777777777777,"variance":1.7091358024691359,"statistic":-0.288966915182209,"p_value":0.7726066958553212}
error: status=257 code=invalid_input input=data reason=every value must be finite (no NaN, no infinity)
```
