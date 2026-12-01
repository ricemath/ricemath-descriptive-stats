# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks (the NaN policy:
  a typed error), the option enums `QuantileType`, `Bias`, `TieMethod`, `Alternative`, `Method`,
  `ZeroMethod`, the result `TestResult`, and the helpers (exact counts, compensated sum, exact floor of a
  product, midpoint, ranks in a sorted slice, tie sum, normal tail).
- `sort_values`, `median` and `rank` (five tie rules), with unit tests and the replay of every fixture
  row (f64 and f32); the generated constants `MAD_NORMAL`, `SN_NORMAL`, `QN_NORMAL`.
- Stub modules and specs for the other 22 functions; fixtures for all of them with an exact rational and
  mpmath oracle, an independent second route and numpy/scipy values; fixture and spec checks in the gate.
