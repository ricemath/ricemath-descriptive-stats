#!/usr/bin/env bash
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the source package into a new virtual environment with no built C library, then runs the replay.
set -euo pipefail
[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/../.." && pwd)
sdist_dir=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
shopt -s nullglob
archives=("$sdist_dir"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $sdist_dir, found ${#archives[@]}" >&2; exit 1; }
work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$work"' EXIT
unset RICEMATH_STATS_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install -q --no-deps --no-build-isolation "${archives[0]}"
else
  mkdir "$work/src"
  tar -xzf "${archives[0]}" -C "$work/src"
  pkg=$(echo "$work"/src/*/)
  (cd "$pkg" && maturin build -q --release --offline --interpreter "$py" --out "$work/wheels")
  "$py" -m pip install -q --no-deps --no-index "$work"/wheels/*.whl
fi
site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$site/pyrmathstats/_lib" ]; then echo "_lib/ exists in the install: $site/pyrmathstats/_lib" >&2; exit 1; fi
# Run outside the repository: only the installed package can load.
cd "$work"
PYTHONDONTWRITEBYTECODE=1 "$py" -I - <<'PY'
import pyrmathstats
from pyrmathstats import _native

module = _native._module_file()
assert module is not None, "the pyo3 module file was not found"
assert _native.LIB._name == str(module), f"ctypes loaded {_native.LIB._name}, not {module}"
PY
RICEMATH_STATS_RESULTS="$results" PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
echo "sdist install check: ok"
