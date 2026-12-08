# Excel Office.js add-in

## Status

The Office.js add-in is implemented and unpublished. Nothing has been published to
AppSource or npm. The XLL chain follows this Office.js chain.

## Functions

All 36 functions use the namespace `STATS` and double precision (`f64`) only.
`U` means the unit of the sample data; variance has units U². Probabilities,
correlations, ranks, proportions, weights and option codes are dimensionless.
Each range is flattened row by row; paired ranges must have equal cell counts.
Inputs stay unchanged, including workspace ranges. Pass numeric cells for data;
workspace contents are ignored, but their cell count is checked.
A vector result spills down a column. Tests spill one row containing statistic
and p-value; the odds-ratio interval spills one row containing lower and upper.
Leave enough empty cells for these results.

The table lists arguments in formula order. In workspace sizes, `n` and `m` count
flattened cells, not worksheet rows. Codes are zero-based; in particular quantile
`kind` 0–8 selects Hyndman-Fan types 1–9 in order. Those types are inverted_cdf,
averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen,
weibull, linear, median_unbiased and normal_unbiased.

| Excel name | Arguments, units and ranges | Rust function |
|---|---|---|
| `STATS.FISHER_CONDITIONAL_ODDS_RATIO` | `table`: 2 by 2 nonnegative integer counts; total below 2^53. | `fisher_conditional_odds_ratio` |
| `STATS.FISHER_EXACT` | `table`: 2 by 2 nonnegative integer counts; total below 2^53.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater. | `fisher_exact` |
| `STATS.FISHER_ODDS_RATIO_INTERVAL` | `table`: 2 by 2 nonnegative integer counts; total below 2^53.; `confidence`: Unitless confidence, finite and strictly between zero and one.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater. | `fisher_odds_ratio_interval` |
| `STATS.HODGES_LEHMANN` | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least n * (n + 1) / 2 cells, n = data.length. | `hodges_lehmann` |
| `STATS.HODGES_LEHMANN_SHIFT` | `x`: Nonempty finite values in the data unit.; `y`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least x.length * y.length cells. | `hodges_lehmann_shift` |
| `STATS.IQR` | `data`: Nonempty finite values in the data unit.; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `iqr` |
| `STATS.KENDALL_TAU_B` | `x`: Sample values in the data unit; at least two finite values.; `y`: Sample values in the data unit; finite, same length as x. | `kendall_tau_b` |
| `STATS.KENDALL_TAU_B_MERGE` | `x`: Sample values in the data unit; at least two finite values.; `y`: Sample values in the data unit; finite, same length as x.; `scratch`: Workspace, unitless; at least 3 * x.length cells. | `kendall_tau_b_merge` |
| `STATS.KURTOSIS` | `data`: Finite values in the data unit; at least one value, corrected four.; `bias`: Unitless code: 0 biased, 1 corrected. | `kurtosis` |
| `STATS.MAD` | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least data.length cells. | `mad` |
| `STATS.MAD_NORMAL` | `data`: Nonempty finite values in the data unit.; `scratch`: Workspace, unitless; at least data.length cells. | `mad_normal` |
| `STATS.MANN_WHITNEY` | `x`: Sample values in the data unit; nonempty and finite.; `y`: Sample values in the data unit; nonempty and finite.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater.; `method`: Unitless code: 0 exact (no pooled ties, C(m+n,m) <= 2^51), 1 asymptotic.; `continuity`: Unitless flag: 0 false, 1 true; ignored for exact probabilities.; `scratch`: Workspace, unitless; at least m+n cells, exact also floor(m*n/2)+1. | `mann_whitney` |
| `STATS.MEAN` | `data`: Finite values in the data unit; nonempty. | `mean` |
| `STATS.MEDIAN` | `data`: Nonempty finite values in the data unit. | `median` |
| `STATS.PEARSON` | `x`: Sample values in the data unit. At least two finite values.; `y`: Sample values in the data unit. Equal length to x. At least two finite values. | `pearson` |
| `STATS.PEARSON_TEST` | `x`: Sample values in the data unit. At least three finite values.; `y`: Sample values in the data unit. Equal length to x. At least three finite values.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater. | `pearson_test` |
| `STATS.QN` | `data`: At least two finite values in the data unit.; `scratch`: Workspace, unitless; at least n * (n - 1) / 2 cells, n = data.length. | `qn` |
| `STATS.QUANTILE` | `data`: Nonempty finite values in the data unit.; `p`: Unitless finite probability in [0, 1].; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `quantile` |
| `STATS.QUANTILE_SORTED` | `sorted`: Nonempty finite values in ascending order, in the data unit.; `p`: Unitless finite probability in [0, 1].; `kind`: Unitless code 0 to 8: inverted_cdf, averaged_inverted_cdf, closest_observation, interpolated_inverted_cdf, hazen, weibull, linear, median_unbiased, normal_unbiased (types 1 to 9). | `quantile_sorted` |
| `STATS.RANK` | `data`: Nonempty finite values in the data unit.; `method`: Unitless code: 0 average, 1 min, 2 max, 3 dense, 4 ordinal.; `order`: Workspace, unitless; at least data.length cells.; `out`: Output workspace, unitless; at least data.length cells. | `rank` |
| `STATS.SKEWNESS` | `data`: Finite values in the data unit; at least one value, corrected three.; `bias`: Unitless code: 0 biased, 1 corrected. | `skewness` |
| `STATS.SN` | `data`: At least two finite values in the data unit.; `scratch`: Workspace, unitless; at least 2 * data.length cells. | `sn` |
| `STATS.SORT_VALUES` | `data`: Finite values in the data unit; empty is allowed. | `sort_values` |
| `STATS.SPEARMAN` | `x`: Sample values in the data unit. At least two finite values.; `y`: Sample values in the data unit. Equal length to x. At least two finite values.; `scratch`: Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged. | `spearman` |
| `STATS.SPEARMAN_TEST` | `x`: Sample values in the data unit. At least three finite values.; `y`: Sample values in the data unit. Equal length to x. At least three finite values.; `alternative`: Alternative, unitless: 0 two-sided, 1 less, 2 greater.; `scratch`: Workspace, unitless, at least 3 * x.length cells. Inputs stay unchanged. | `spearman_test` |
| `STATS.TRIMMED_MEAN` | `data`: Nonempty finite values in the data unit.; `proportion`: Unitless finite cut proportion in [0, 0.5). | `trimmed_mean` |
| `STATS.VARIANCE` | `data`: Finite values in the data unit; at least one value, corrected two.; `bias`: Unitless code: 0 biased, 1 corrected. | `variance` |
| `STATS.WEIGHTED_MEAN` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_mean` |
| `STATS.WEIGHTED_MEDIAN` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, matching data length; positive finite sum. | `weighted_median` |
| `STATS.WEIGHTED_QUANTILE` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, matching data length; positive finite sum.; `p`: Unitless finite probability in [0, 1]. | `weighted_quantile` |
| `STATS.WEIGHTED_QUANTILE_SORTED` | `sorted`: Nonempty finite values in ascending order, in the data unit.; `weights`: Unitless finite nonnegative weights, matching sorted length; positive finite sum.; `p`: Unitless finite probability in [0, 1]. | `weighted_quantile_sorted` |
| `STATS.WEIGHTED_VARIANCE` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_variance` |
| `STATS.WEIGHTED_VARIANCE_FREQUENCY` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_variance_frequency` |
| `STATS.WEIGHTED_VARIANCE_RELIABILITY` | `data`: Nonempty finite values in the data unit.; `weights`: Unitless finite nonnegative weights, same length as data, positive sum; real weights allowed. | `weighted_variance_reliability` |
| `STATS.WILCOXON` | `data`: Nonempty finite paired differences in the data unit.; `zero`: Unitless code: 0 wilcox, 1 pratt, 2 zsplit.; `alternative`: Unitless code: 0 two-sided, 1 less, 2 greater.; `method`: Unitless code: 0 exact (no ranked zeros or tied magnitudes, r < 53), 1 asymptotic.; `continuity`: Unitless code: 0 false, 1 true; applies to the approximation.; `scratch`: Workspace, unitless; at least n cells, exact also floor(r * (r + 1) / 4) + 1; r excludes zeros only for wilcox. | `wilcoxon` |
| `STATS.WINSORIZED_MEAN` | `data`: Nonempty finite values in the data unit.; `proportion`: Unitless finite cut proportion in [0, 0.5). | `winsorized_mean` |

Locations, quantiles and robust scales return U; variances return U². Skewness,
excess kurtosis, correlations, odds ratios and all test outputs are dimensionless.
`SORT_VALUES` returns sorted U values; `RANK` returns dimensionless ranks. Bias 0
uses the biased denominator, bias 1 the corrected denominator. Rank method codes
0–4 mean average, min, max, dense and ordinal. Method 0 requests exact rank-test
probabilities; method 1 requests the normal approximation. There is no automatic
method selection. Sn and Qn use asymptotic constants without small-sample factors.
Hyndman-Fan types 1–3 and tail cut counts use the exact product of the binary
probability and the sample count; results can differ at jumps from other packages.

## Errors

| Condition | Cell | Message |
|---|---|---|
| Invalid input or no finite result (`invalid_input`, `no_value`) | `#NUM!` | Code, input name when present, and reason |
| Other `StatsError`, including malformed module calls | `#VALUE!` | Code, input name when present, and reason |

The runtime supplies `CustomFunctions.Error`; its message is available in the
cell's error details (hover or select the cell). For example, an invalid `p`
names `(p)` in the message. Non-`StatsError` exceptions pass through unchanged.
`#N/A` has a runtime code association but no current statistical error maps to it.
Zero spread gives no value for skewness, kurtosis and correlations. Fisher odds
ratios can legitimately return infinity or NaN at boundary tables; these are
successful module results, and are not converted to `StatsError` by this layer.

## How it works

The manifest starts `excel/src/functions.html` as a long-lived shared runtime.
That page loads Office.js and `register.js`. After Office is ready, registration
fetches the WebAssembly bytes, loads the wrapper, calls `setEngine`, installs the
Office error constructor and associates each function id. The manifest uses the
namespace `STATS`.

`excel/generated/functions.json` is generated from the JSDoc in
`excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`; do not edit it
by hand. `functions-json --check` compares the generated text without writing.
The TypeScript functions flatten ranges, validate option codes and workspace
sizes, then call `wasm/js/stats.js`. The Rust `wasm/` module calls the same core
statistics as the other bindings. Scratch memory belongs to the module; Excel
workspace arguments preserve the Rust API's required capacity checks.

## Build and sideload

Owner steps (not run by the gate):

1. Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
   Build the module from the repository root:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-descriptive-stats-wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

2. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate
   trusted by the Excel host. Preserve the directory layout. The module must be
   present as `excel/src/ricemath_descriptive_stats_wasm.wasm` beneath the served directory.
3. In an Excel host with CustomFunctionsRuntime 1.1 and SharedRuntime 1.1 support,
   use **Insert > Add-ins > Upload My Add-in**, and select
   `target/excel/dist/excel/manifest.xml`. Enter a formula from the example below.

The localhost URLs in the manifest are sideload placeholders. They do not name a
published service. The local `check-manifest` command checks XML and resource
references; it does not replace the online `office-addin-manifest validate`
owner check. Run that validator against the manifest separately before sharing
the add-in. No online validation, HTTPS server or Excel host is needed for the
Node tests.

## Lint and tests

Install host tools outside the repository (owner setup):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The tool prefix defaults to `~/.local/share/ricemath-js-tools`;
`RICEMATH_JS_TOOLS` overrides it for the ESLint configuration. Add that prefix's
`node_modules/.bin` to `PATH` for the commands below. TypeScript is erasable and
Node 22 runs it with `--experimental-strip-types`.
An ESLint exception uses the smallest scope and a reason, for example
`// eslint-disable-next-line rule-name -- reason`. Do not weaken lint rules.

The current `tools/gate.sh` builds and replays WebAssembly and checks the example
in `docs/wasm.md`; it does not yet invoke the Excel checks. Run the project gate
and the Excel checks separately from the repository root:

```sh
nice -n 10 tools/gate.sh
node excel/tools/addin.mjs functions-json --check
node excel/tools/addin.mjs check-manifest
tsc -p excel/tsconfig.json
prettier --check excel/examples/example.ts excel/tests/docs.test.ts
RICEMATH_STATS_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm" \
RICEMATH_STATS_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
node --experimental-strip-types --test excel/tests/*.test.ts
```

The existing ESLint configuration uses a source-only TypeScript project. For the
Node example and documentation test, supply a TypeScript program that resolves
Node types from the host prefix, while keeping the same lint rules:

```sh
node --input-type=module <<'JS'
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
const prefix = process.env.RICEMATH_JS_TOOLS ?? `${process.env.HOME}/.local/share/ricemath-js-tools`;
const require = createRequire(`${prefix}/node_modules/typescript/package.json`);
const ts = require('typescript');
const { ESLint } = require('eslint');
const files = ['excel/examples/example.ts', 'excel/tests/docs.test.ts'].map(p => resolve(p));
const program = ts.createProgram(files, {
  strict: true, noEmit: true, target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.NodeNext, moduleResolution: ts.ModuleResolutionKind.NodeNext,
  allowImportingTsExtensions: true, erasableSyntaxOnly: true, noUncheckedIndexedAccess: true,
  types: ['node'], typeRoots: [`${prefix}/node_modules/@types`],
});
const diagnostics = ts.getPreEmitDiagnostics(program);
for (const d of diagnostics) console.error(ts.flattenDiagnosticMessageText(d.messageText, '\n'));
const eslint = new ESLint({ cwd: resolve('excel'), overrideConfig: [{
  files: ['examples/example.ts', 'tests/docs.test.ts'],
  languageOptions: { parserOptions: { projectService: false, programs: [program] } },
}] });
const results = await eslint.lintFiles(files);
console.log(await (await eslint.loadFormatter('stylish')).format(results));
process.exitCode = diagnostics.length || results.some(r => r.errorCount || r.warningCount) ? 1 : 0;
JS
```

The gate creates the native `fixture_results.tsv` used by the Excel replay.
The tests need Node and the built module, with no Excel installation. They check
error translation, wrapper parity, all native f64 replay rows, metadata,
manifest resources, runtime registration and build layout. `docs.test.ts` runs
the example against `RICEMATH_STATS_WASM`, compares every output line and the
source block below, and checks that the function table names every metadata id.
A changed output line fails with its one-based output line number.

## Example

Run from the repository root with the module path as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm
```

The formulas use English Excel array and argument separators. Numeric results
show 12 significant digits. The last row deliberately makes a malformed module
call to demonstrate `#VALUE!` translation; it is a diagnostic, not a worksheet
formula. The invalid quantile is an ordinary worksheet `#NUM!` example.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (12 significant digits)
=STATS.MEAN({1,2,4,8}) | 3.75000000000
=STATS.QUANTILE({1,2,4,8},0.75,6) | 5.00000000000
=STATS.TRIMMED_MEAN({1,2,4,8},0.25) | 3.00000000000
=STATS.MAD_NORMAL({1,2,4,8},{0,0,0,0}) | 2.22390332776
=STATS.PEARSON({1,2,4,8},{1,3,6,7}) | 0.909103505103
=STATS.QUANTILE({1,2,4,8},2,6) | #NUM! (p): must be finite, at least 0 and at most 1
Malformed module call (diagnostic) | #VALUE!: unknown function: unknown
```

```ts
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/stats.js";
import { call, setEngine } from "../src/engine.ts";
import { madNormal, mean, pearson, quantile, trimmedMean } from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("usage: example.ts <module.wasm>");
const loaded = await load(await readFile(modulePath));
setEngine(loaded);
const data = [[1, 2, 4, 8]];
const scratch = [[0, 0, 0, 0]];
const formulas: [string, () => number][] = [
  ["=STATS.MEAN({1,2,4,8})", (): number => mean(data)],
  ["=STATS.QUANTILE({1,2,4,8},0.75,6)", (): number => quantile(data, 0.75, 6)],
  ["=STATS.TRIMMED_MEAN({1,2,4,8},0.25)", (): number => trimmedMean(data, 0.25)],
  ["=STATS.MAD_NORMAL({1,2,4,8},{0,0,0,0})", (): number => madNormal(data, scratch)],
  ["=STATS.PEARSON({1,2,4,8},{1,3,6,7})", (): number => pearson(data, [[1, 3, 6, 7]])],
  ["=STATS.QUANTILE({1,2,4,8},2,6)", (): number => quantile(data, 2, 6)],
  [
    "Malformed module call (diagnostic)",
    (): number =>
      call((): number => {
        loaded.f64.call("unknown", []);
        throw new Error("expected a bad-call error");
      }),
  ],
];
console.log("Formula | Result (12 significant digits)");
for (const [formula, evaluate] of formulas) {
  try {
    console.log(`${formula} | ${evaluate().toPrecision(12)}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    const code: unknown = Reflect.get(error, "code");
    if (code !== "#NUM!" && code !== "#VALUE!") throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
```
