#!/usr/bin/env bash
# Build, install and test the R package. Run after the C library release build.
set -euo pipefail
cd "$(dirname "$0")/.."
export RICEMATH_STATS_ROOT="$PWD"
out="$PWD/target/r"
mkdir -p "$out/lib" "$out/pkg"
cp -r r/. "$out/pkg/"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include r/tests/c_results.c \
  target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o "$out/c_results"
"$out/c_results" > "$out/c_results.tsv"
export RICEMATH_R_C_RESULTS="$out/c_results.tsv"
R CMD INSTALL --preclean --library="$out/lib" "$out/pkg"
export R_LIBS="$out/lib${R_LIBS:+:$R_LIBS}"
(cd r/tests && Rscript testthat.R)
