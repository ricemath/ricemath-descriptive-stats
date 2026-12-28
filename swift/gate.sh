#!/usr/bin/env bash
# Gate step of the Swift package: generator check, build and tests with warnings as errors, page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Swift gate: $tool is not installed" >&2; exit 1; }
done

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-descriptive-stats-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_descriptive_stats_capi.so" ] || {
  echo "ERROR: Swift gate: the C library was not built" >&2
  exit 1
}

out="$PWD/target/swift"
mkdir -p "$out"
link=(-Xlinker -L"$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")

# The tests read the replay data of tests/fixtures, which is part of the repository.
log="$out/test.log"
swift test --package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors "${link[@]}" 2>&1 | tee "$log"
if grep -qiE "skipped|warning:" "$log"; then
  echo "ERROR: Swift gate: the test log has a skipped test or a warning" >&2
  exit 1
fi
count="$(grep -E "Executed [0-9]+ tests?, with 0 failures \(0 unexpected\)" "$log" | tail -n 1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
if [ -z "$count" ] || [ "$count" -lt 1 ]; then
  echo "ERROR: Swift gate: no XCTest test ran, or a test failed" >&2
  exit 1
fi
grep -q "rows within bounds" "$log" || { echo "ERROR: Swift gate: the replay did not run" >&2; exit 1; }

# The example, its manifest and its output come from the page.
example="$out/example-package"
find "$example" -mindepth 1 -delete 2>/dev/null || true
mkdir -p "$example/Sources/Example"
python3 -I - "$example" "$PWD" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[2])
text = (root / "swift/README.md").read_text(encoding="utf-8")
manifest = re.search(r"Save this as `Package.swift`:\n\n```swift\n(.*?)```", text, re.DOTALL)
code = re.search(r"Save this as `Sources/Example/main.swift`:\n\n```swift\n(.*?)```", text, re.DOTALL)
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
if not manifest or not code or not want:
    sys.exit("the page has no manifest, no example or no output")
target = Path(sys.argv[1])
body = manifest[1].replace("/path/to/ricemath-descriptive-stats", str(root))
(target / "Package.swift").write_text(body, encoding="utf-8")
(target / "Sources/Example/main.swift").write_text(code[1], encoding="utf-8")
(target / "expected.txt").write_text(want[1], encoding="utf-8")
PY
swift build --package-path "$example" --scratch-path "$out/example-build" -Xswiftc -warnings-as-errors "${link[@]}"
LD_LIBRARY_PATH="$lib_dir" "$out/example-build/debug/Example" > "$example/actual.txt"
diff -u "$example/expected.txt" "$example/actual.txt"
echo "Swift: $count tests and the page example ok"
