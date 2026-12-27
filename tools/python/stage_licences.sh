#!/usr/bin/env bash
# Copies the licence files and NOTICE of the repository root into python/, so that maturin
# puts them in the wheel. Run from the repository root before each `maturin build`.
# Stops when one of the files is missing in the root: maturin itself gives no error for that.
set -euo pipefail

for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$licence" ]; then
    echo "stage_licences: $licence is missing in the repository root" >&2
    exit 1
  fi
done
for licence in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$licence" python/
done
echo "stage_licences: LICENSE-MIT, LICENSE-APACHE and NOTICE copied to python/"
