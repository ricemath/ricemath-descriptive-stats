#!/usr/bin/env bash
# Gate step of the Kotlin package: generator check, compile with -Werror, tests, page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Kotlin gate: $tool is not installed" >&2; exit 1; }
done
kotlinc_real="$(readlink -f "$(command -v kotlinc)")"
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "ERROR: Kotlin gate: kotlin-stdlib.jar is not in $(dirname "$kotlinc_real")/../lib" >&2; exit 1; }

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-descriptive-stats-capi
lib="$PWD/target/release/libricemath_descriptive_stats_capi.so"
[ -f "$lib" ] || { echo "ERROR: Kotlin gate: $lib was not built" >&2; exit 1; }

out=target/kotlin
mkdir -p "$out"
for dir in java classes test example; do
  find "$out/$dir" -mindepth 1 -delete 2>/dev/null || true
  mkdir -p "$out/$dir"
done
javac --release 22 -d "$out/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/test" kotlin/src/test/kotlin/*.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$lib" "$@"
}
cp_test="$out/java:$out/classes:$out/test:$stdlib"
for name in coverage replay errors page; do
  run -cp "$cp_test" TestMainKt "$name"
done

# The example and its output come from the page.
python3 -I - "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("kotlin/README.md").read_text(encoding="utf-8")
code = re.search(r"Save this as `Example.kt`:\n\n```kotlin\n(.*?)```", text, re.DOTALL)
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
if not code or not want:
    sys.exit("the page has no example or no output")
Path(sys.argv[1], "Example.kt").write_text(code[1], encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(want[1], encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example" "$out/example/Example.kt"
run -cp "$out/java:$out/classes:$out/example:$stdlib" ExampleKt > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Kotlin: tests and page example ok"
