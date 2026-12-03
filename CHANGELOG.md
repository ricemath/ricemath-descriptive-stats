# Changelog

## Unreleased

- `python/`: unpublished ctypes package for all 36 functions in both precisions, with fixture replay, thread tests and a checked example (`docs/python.md`).
- `capi/`: unpublished C library for 36 statistical functions (72 precision entry points and 3 helpers), with error details, replay and thread tests, documentation and a gate-checked example.
- `wasm/`: unpublished WebAssembly module and JavaScript wrapper for the 36 functions, with a gate-checked fixture replay, type check and Node example (`docs/wasm.md`).

## 0.1.0 (no date: the owner adds it)

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks (the NaN policy:
  a typed error), the option enums `QuantileType`, `Bias`, `TieMethod`, `Alternative`, `Method`,
  `ZeroMethod`, the result `TestResult`, and the helpers (exact counts, compensated sum, exact floor of a
  product, midpoint, ranks in a sorted slice, tie sum, normal tail).
- `sort_values`, `median` and `rank` (five tie rules), with unit tests and the replay of every fixture
  row (f64 and f32); the generated constants `MAD_NORMAL`, `SN_NORMAL`, `QN_NORMAL`.
- Stub modules and specs for the other 22 functions; fixtures for all of them with an exact rational and
  mpmath oracle, an independent second route and numpy/scipy values; fixture and spec checks in the gate.
- The 22 functions of the rows: `quantile`, `quantile_sorted`, `iqr`; `mean`, `variance`, `skewness`,
  `kurtosis`, `weighted_mean`, `weighted_variance`; `trimmed_mean`, `winsorized_mean`, `hodges_lehmann`;
  `mad`, `mad_normal`, `sn`, `qn`; `mann_whitney`; `wilcoxon`; `fisher_exact`; `pearson`, `spearman`,
  `kendall_tau_b`.
- Crate-root re-exports of the 25 functions and `docs/validation-report.json` (checked by the gate).
- Version 0.1.0 with `publish = false`; README function table; `docs/release-checklist-0.1.md`.
