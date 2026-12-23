#!/usr/bin/env bash
# Usage: java/build-jar.sh OUT.jar CLASSES_DIR PLATFORM=LIBRARY_FILE...
# Packs the compiled classes and each native library as native/<platform>/<file name>.
set -euo pipefail
out=$1; classes=$2; shift 2
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
for pair in "$@"; do
  platform=${pair%%=*}; file=${pair#*=}
  mkdir -p "$stage/native/$platform"
  cp "$file" "$stage/native/$platform/$(basename "$file")"
done
args=(-C "$classes" .)
if [ -d "$stage/native" ]; then args+=(-C "$stage" native); fi
jar --create --file "$out" "${args[@]}"
