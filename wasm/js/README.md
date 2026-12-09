# @ricemath/stats

This package calculates sample quantiles, moments, robust location, robust scale, correlations and the
Mann-Whitney U, Wilcoxon signed-rank and Fisher exact tests. Every number comes from the `stats.wasm` file in
this package. The JavaScript wrapper only moves numbers into the module and out of it.

## Install

```sh
npm install @ricemath/stats
```

You must have Node 22 or later. The package is an ES module only. Use `import`, not `require`.
The package has no dependencies.

## Example (Node)

Save this program as `example.mjs`. Then run `node example.mjs`. Each `// =>` comment shows one output line.

```js
import { load, StatsError } from "@ricemath/stats";

const m = await load(); // loads the stats.wasm file of this package
const data = [4, 1, 3, 2];

console.log(m.f64.mean(data));
// => 2.5
console.log(m.f64.quantile(data, 0.75, 6)); // code 6 is Hyndman-Fan type 7
// => 3.25
console.log(m.f64.variance(data, 1)); // code 1 is the corrected variance
// => 1.6666666666666667

try {
  m.f64.mean([1, Number.NaN]);
} catch (e) {
  if (!(e instanceof StatsError)) throw e;
  console.log(e.code, e.input, e.reason);
  // => invalid_input data every value must be finite (no NaN, no infinity)
}
```

## Example (browser)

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

`await load(source)` gives `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` computes in double precision. `f32` computes in single precision. The two objects have the same members.
An input slice is a number array, a `Float32Array` or a `Float64Array`. The package never changes your input.
A table is `[[a, b], [c, d]]` with counts that are not negative. A count is a safe integer or a `bigint`.

Options are number codes:

| Argument | Codes |
|---|---|
| `bias` | 0 biased, 1 corrected |
| `method` of `rank` | 0 average, 1 min, 2 max, 3 dense, 4 ordinal |
| `kind` | 0 through 8 select Hyndman-Fan types 1 through 9 |
| `alternative` | 0 two-sided, 1 less, 2 greater |
| `method` of a test | 0 exact, 1 asymptotic |
| `continuity` | `false` or `true` (0 or 1) |
| `zero` | 0 Wilcox, 1 Pratt, 2 Zsplit |

| Export or member | Gives |
|---|---|
| `load(source?)` | The loaded module. |
| `STATUS` | The frozen status kinds. |
| `StatsError` | The error class. |
| `call(name, args)` | The result of a module function name with arguments packed as the module ABI says. |
| `mean(data)` | Arithmetic mean. |
| `variance(data, bias)` | Variance. |
| `skewness(data, bias)` | Skewness. |
| `kurtosis(data, bias)` | Excess kurtosis. |
| `weightedMean(data, weights)` | Weighted mean. |
| `weightedVariance(data, weights)` | Weighted variance, biased form. |
| `weightedVarianceFrequency(data, weights)` | Weighted variance for frequency weights. |
| `weightedVarianceReliability(data, weights)` | Weighted variance for reliability weights. |
| `sortValues(data)` | A sorted copy of the data. |
| `median(data)` | Median. |
| `rank(data, method)` | Ranks in the order of the input. |
| `quantile(data, p, kind)` | Sample quantile. |
| `quantileSorted(sorted, p, kind)` | Sample quantile of data in ascending order. |
| `iqr(data, kind)` | Interquartile range. |
| `weightedQuantile(data, weights, p)` | Weighted quantile. |
| `weightedQuantileSorted(sorted, weights, p)` | Weighted quantile of data in ascending order. |
| `weightedMedian(data, weights)` | Weighted median. |
| `trimmedMean(data, proportion)` | Trimmed mean. |
| `winsorizedMean(data, proportion)` | Winsorized mean. |
| `hodgesLehmann(data)` | Hodges-Lehmann location estimate. |
| `hodgesLehmannShift(x, y)` | Hodges-Lehmann shift of two samples. |
| `mad(data)` | Median absolute deviation. |
| `madNormal(data)` | Median absolute deviation, scaled to the normal standard deviation. |
| `sn(data)` | Rousseeuw-Croux Sn scale. |
| `qn(data)` | Rousseeuw-Croux Qn scale. |
| `mannWhitney(x, y, alternative, method, continuity)` | Mann-Whitney U test: `{statistic, p_value}`. |
| `wilcoxon(data, zero, alternative, method, continuity)` | Wilcoxon signed-rank test: `{statistic, p_value}`. |
| `fisherExact(table, alternative)` | Fisher exact test: `{statistic, p_value}`. |
| `fisherConditionalOddsRatio(table)` | Conditional maximum-likelihood odds ratio. |
| `fisherOddsRatioInterval(table, confidence, alternative)` | Odds ratio interval: `{lower, upper}`. |
| `pearson(x, y)` | Pearson correlation. |
| `pearsonTest(x, y, alternative)` | Pearson correlation test: `{statistic, p_value}`. |
| `spearman(x, y)` | Spearman correlation. |
| `spearmanTest(x, y, alternative)` | Spearman correlation test: `{statistic, p_value}`. |
| `kendallTauB(x, y)` | Kendall tau-b correlation. |
| `kendallTauBMerge(x, y)` | The same Kendall tau-b, with a faster method for long samples. |

The file `stats.d.ts` also gives the types `Slice`, `Table`, `TestResult`, `Interval`, `Result`,
`ErrorDetail` and `Functions`.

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
Thus use `code`, not `status`, to find the kind.

| Kind | `code` | Meaning |
|---|---|---|
| 1 | `invalid_input` | An input or an option is not valid. |
| 2 | `no_value` | The inputs are valid, but there is no value. |
| 3 | `null_pointer` | A required pointer is null. |
| 4 | `panic` | The C library caught an internal panic. |
| 5 | `unknown_error` | The error is not recognized. |
| 100 | `bad_call` | The call is wrong, for example an unknown name or a wrong argument count. |

A panic inside the module is a `WebAssembly.RuntimeError`, not a `StatsError`.

## Numbers and accuracy

- Results are JavaScript numbers, arrays of numbers or frozen objects.
- The `f32` members compute in single precision and round each result to f32.
- The package has no units. A mean, a median or a quantile has the unit of your data. A variance has the
  square of that unit. Correlations and p-values have no unit.
- A test replays the fixture inputs under Node. It compares every result bit with the native build.
- A successful NaN result is always the positive quiet NaN.
- The 32-bit address space of the module does not reduce the count limit of the exact Mann-Whitney test.
- One call accepts at most 16777216 argument slots. More is a `bad_call`.
- Use one module instance in each thread. Calls on one instance are synchronous.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-descriptive-stats/blob/HEAD/docs/wasm.md) for the module ABI,
the wrapper rules and the build from source.

## Licence

MIT OR Apache-2.0, at your option. See the files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` in the package.
