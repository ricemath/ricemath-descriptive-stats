#!/usr/bin/env bash
# Build the npm package content of wasm/js/: the wasm32-unknown-unknown module and the licence files.
# The copied files are git-ignored. Nothing is published here.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm" wasm/js/stats.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "npm package content ready in wasm/js/"
