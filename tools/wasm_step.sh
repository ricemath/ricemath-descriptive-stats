#!/usr/bin/env bash
# Run only the WebAssembly step of the gate and keep its output in target/wasm/step.log.
set -uo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
mkdir -p target/wasm
{
  cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-descriptive-stats-wasm
  cp target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm target/wasm/ricemath_descriptive_stats_wasm.wasm
  node wasm/tests/check-types.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm
  cargo run --offline --locked -j 2 --quiet -p ricemath-descriptive-stats-wasm --example fixture_results -- all > target/wasm/fixture_results.tsv
  node wasm/tests/replay.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm target/wasm/fixture_results.tsv
  echo "exit $?"
} > target/wasm/step.log 2>&1
