# Release checklist 0.1 (owner steps)

Nothing is published and no tag is pushed. The owner runs these steps from a clean checkout of the head.

## Steps

1. Gate: `tools/gate.sh` (last line `GATE GREEN`).
2. Licence check of the dependency tree (only `libm`): `cargo deny check licenses` (if `cargo-deny` is installed; `deny.toml` is in the repository).
3. Review the package file list: `cargo package --offline --list` (see the list below; it needs no network here because `libm` is in the local registry cache).
4. Remove the line `publish = false` from `Cargo.toml` (the guard that refuses `cargo publish`).
5. Dry run: `cargo publish --dry-run`.
6. Add the date to `## 0.1.0` in `CHANGELOG.md` and to `CITATION.cff` if wanted; commit.
7. Tag: `git tag v0.1.0`, then `git push origin v0.1.0`.
8. Publish: `cargo publish`.

## Facts the owner decides

- The crate name `ricemath-stats`: free on crates.io? (not checked: no network).
- The repository URL in `Cargo.toml` (`https://github.com/ricemath/ricemath-stats-rust`) and its visibility (public before publish).
- Decisions of `PLAN.md` open to change (list "Decisions of the seed session", items 1 to 9): the NaN policy, in-place sorting, exact products for jump quantiles (differs from numpy at some points), the Mann-Whitney and Wilcoxon statistics, the Fisher two-sided rule, the biased weighted variance, the Sn and Qn constants without small-sample factors, and what waits for 0.2 (item 10).
- No CI workflow file exists; adding one is an owner step.

## Package file list

`cargo package --offline --list --allow-dirty` (run on the head of the row; `tools/oracle/` holds the generator sources and its README, which the fixture checks in the package need; both licence files are present). The 4 fixture files and `tests/fixtures.rs` are included.

```
.cargo/config.toml
.cargo_vcs_info.json
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/release-checklist-0.1.md
docs/validation-report.json
docs/worker-notes/demand-8fe4eeb8fa494a53a969ac019ea946c2.md
examples/validation_report.rs
rust-toolchain.toml
spec/correlation.yaml
spec/fisher.yaml
spec/location.yaml
spec/mann_whitney.yaml
spec/moments.yaml
spec/order.yaml
spec/quantile.yaml
spec/scale.yaml
spec/wilcoxon.yaml
src/correlation.rs
src/error.rs
src/fisher.rs
src/float.rs
src/generated/consts.rs
src/lib.rs
src/location.rs
src/mann_whitney.rs
src/moments.rs
src/order.rs
src/quantile.rs
src/scale.rs
src/support.rs
src/types.rs
src/wilcoxon.rs
tests/common/mod.rs
tests/correlation.rs
tests/fisher.rs
tests/fixtures/MANIFEST
tests/fixtures/samples.tsv
tests/fixtures/values.tsv
tests/fixtures/values_f32.tsv
tests/fixtures.rs
tests/location.rs
tests/mann_whitney.rs
tests/moments.rs
tests/order.rs
tests/quantile.rs
tests/reexports.rs
tests/replay_guard.rs
tests/scale.rs
tests/wilcoxon.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/lint/baseline.txt
tools/lint/check_lints.py
tools/lint/clang-tidy.yaml
tools/lint/clippy.toml
tools/lint/ruff-baseline.toml
tools/lint/ruff.toml
tools/lint/tsconfig.lint.json
tools/oracle/README.md
tools/oracle/formulas.py
tools/oracle/gen_fixtures.py
```

Note: the list contains the worker notes file of the factory (`docs/worker-notes/`); remove that folder before the package step if it is still there.
