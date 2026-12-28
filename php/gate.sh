#!/usr/bin/env bash
# Gate of the PHP package: generator check, build of the C library, syntax check and the tests.
set -euo pipefail
here="${BASH_SOURCE[0]%/*}"
[ "$here" = "${BASH_SOURCE[0]}" ] && here=.
cd "$here/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "PHP: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "PHP: the extension ffi is not loaded" >&2; exit 1; }

bash -n php/gate.sh
python3 -I tools/gen_php.py --check
if command -v ruff >/dev/null 2>&1; then
    ruff check --no-cache --config tools/lint/ruff.toml tools/gen_php.py
fi

nice -n 10 cargo build --release --offline --locked -p ricemath-descriptive-stats-capi
case "$(uname -s)" in
    Darwin) library="$PWD/target/release/libricemath_descriptive_stats_capi.dylib" ;;
    MINGW* | MSYS* | CYGWIN*) library="$PWD/target/release/ricemath_descriptive_stats_capi.dll" ;;
    *) library="$PWD/target/release/libricemath_descriptive_stats_capi.so" ;;
esac
test -f "$library" || { echo "PHP: the C library was not built: $library" >&2; exit 1; }
export RICEMATH_DESCRIPTIVE_STATS_LIB="$library"
mkdir -p target/php

for file in php/src/*.php php/tests/*.php; do
    php -l "$file" >/dev/null
done
for test in coverage errors loader replay page; do
    echo "PHP test: $test"
    php -d ffi.enable=1 "php/tests/$test.php" | tee "target/php/$test.out" | { grep -v "^no replay data:" || true; }
done
echo "PHP package tests passed"
