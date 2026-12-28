#!/usr/bin/env bash
# Gate step of the Visual Basic package: build with warnings as errors, tests, page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
command -v cargo >/dev/null 2>&1 || { echo "ERROR: Visual Basic gate: cargo is not installed" >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "ERROR: Visual Basic gate: python3 is not installed" >&2; exit 1; }

cargo build --release --offline --locked -p ricemath-descriptive-stats-capi
case "$(uname -s)" in
  Darwin) lib="$PWD/target/release/libricemath_descriptive_stats_capi.dylib" ;;
  *) lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" ;;
esac
[ -f "$lib" ] || { echo "ERROR: Visual Basic gate: $lib was not built" >&2; exit 1; }

# The replay data is in tests/fixtures/, committed; no command writes it.
out=target/vb
mkdir -p "$out"
rm -rf "$out/nosrc" "$out/example"
mkdir -p "$out/nosrc" "$out/example"
nosrc="$PWD/$out/nosrc"

# The example and its output come from the page.
python3 -I - "$out/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("vb/README.md").read_text(encoding="utf-8")
code = re.search(r"Save this as `Program.vb`:\n\n```vb\n(.*?)```", text, re.DOTALL)
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", text, re.DOTALL)
if not code or not want:
    sys.exit("the page has no example or no output")
Path(sys.argv[1], "Program.vb").write_text(code[1], encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(want[1], encoding="utf-8")
PY

for project in vb/example/Example.vbproj vb/tests/RiceMath.DescriptiveStats.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$nosrc"
  dotnet build "$project" -c Release --no-restore -warnaserror
done

export RICEMATH_DESCRIPTIVE_STATS_LIB="$lib"
dotnet target/vb/bin/RiceMath.DescriptiveStats.Vb.Tests/Release/net10.0/RiceMath.DescriptiveStats.Vb.Tests.dll

# Build and run the example from the text of the page.
dotnet build vb/example/Example.vbproj -c Release --no-restore -warnaserror -p:ExampleSource="$PWD/$out/example/Program.vb"
dotnet target/vb/bin/Example/Release/net10.0/Example.dll > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Visual Basic: tests and page example ok"
