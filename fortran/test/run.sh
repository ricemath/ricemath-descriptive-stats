#!/usr/bin/env bash
# Build the Fortran package with fpm and run its tests against the built C library.
# Usage: fortran/test/run.sh   (after: cargo build --release -p ricemath-descriptive-stats-capi)
set -euo pipefail
export PATH="$PATH:$HOME/.local/rlang/bin"
root="$(cd "$(dirname "$0")/../.." && pwd)"
lib="$root/target/release"
test -e "$lib/libricemath_descriptive_stats_capi.so" || { echo "build the C library first" >&2; exit 1; }
cd "$root/fortran"
export RICEMATH_DATA="$root/tests/data"
fpm test --link-flag "-L$lib -Wl,-rpath,$lib" -- "$root/tests/fixtures"
