#!/usr/bin/env bash
# Build and run the COBOL tests and the example with GnuCOBOL (cobc 3 or later), once
# against the static C library and once against the shared one. Run after the C library
# release build.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/cobol"
mkdir -p "$out"
lib="$PWD/target/release"
copy="$PWD/cobol/copy"
cobc --version | head -n 1
for kind in static shared; do
  if [ "$kind" = static ]; then
    link=(-Q "$lib/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm")
  else
    link=(-L "$lib" -l ricemath_descriptive_stats_capi -Q "-Wl,-rpath,$lib")
  fi
  cobc -x -free -I "$copy" -o "$out/replay-$kind" "${link[@]}" \
    cobol/tests/replay.cob cobol/tests/rejected.cob cobol/tests/identity.cob
  "$out/replay-$kind" tests/fixtures
  cobc -x -free -I "$copy" -o "$out/functions-$kind" "${link[@]}" cobol/tests/functions.cob
  "$out/functions-$kind" tests/data
  cobc -x -free -I "$copy" -o "$out/samples-$kind" "${link[@]}" cobol/tests/samples.cob
  "$out/samples-$kind" tests/fixtures
  cobc -x -free -I "$copy" -o "$out/ratio-$kind" "${link[@]}" cobol/tests/ratio.cob
  "$out/ratio-$kind" tests/data
  cobc -x -free -I "$copy" -o "$out/regression-$kind" "${link[@]}" cobol/tests/regression.cob
  "$out/regression-$kind" tests/data
  cobc -x -free -I "$copy" -o "$out/streaming-$kind" "${link[@]}" cobol/tests/streaming.cob
  "$out/streaming-$kind" tests/data
  cobc -x -free -I "$copy" -o "$out/summaries-$kind" "${link[@]}" cobol/tests/summaries.cob
  "$out/summaries-$kind" tests/data
  cobc -x -free -I "$copy" -o "$out/example-$kind" "${link[@]}" cobol/examples/example.cob
  "$out/example-$kind" > "$out/example-$kind.txt"
done
diff -u "$out/example-static.txt" "$out/example-shared.txt"
# The page shows the example output between the marks.
awk '
  $0 == "<!-- expected output of cobol/examples/example.cob -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' cobol/README.md > "$out/example-expected.txt"
test -s "$out/example-expected.txt"
diff -u "$out/example-expected.txt" "$out/example-static.txt"
echo "COBOL: ok"
