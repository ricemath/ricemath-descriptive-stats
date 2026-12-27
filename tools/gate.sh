#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# Tool folders this gate adds, once, before any build.
export PATH="$HOME/.local/go/bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export CARGO_NET_OFFLINE=true
# Missing programs make the tests that start them fail, not skip (see tests/tool_present/mod.rs).
export RICEMATH_REPO_TESTS=1

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed name found=0
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  while IFS= read -r name; do
    if [ "$name" = "$1" ]; then
      found=1
      break
    fi
  done <<< "$installed"
  [ "$found" -eq 1 ] || fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy podchecker prove python3 ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null || fail "required Rust component clippy is not installed"

cd "$(dirname "$0")/.."
J="-j 2"
step() { printf '\n== %s\n' "$*"; }

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "user text: no plan row, task name or Row/task STATS- word in the pages, citations and doc comments"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "exact numbers: no rounded decimal text in the files of tools/exact_scope.txt"
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py

step "bibliography: every public function has an entry or a gap line"
python3 -I tools/bibliography.py --check

# pin-check: start
# A uses line is pinned only as: uses: OWNER/REPO[/PATH]@<40 hex> # TAG
check_workflow_action_pins() {
  local f line trimmed action left hex tag owner
  [ -d .github/workflows ] || return 0
  for f in .github/workflows/*.yml; do
    [ -f "$f" ] || continue
    while IFS= read -r line || [ -n "$line" ]; do
      trimmed="${line#"${line%%[![:space:]]*}"}"
      trimmed="${trimmed%"${trimmed##*[![:space:]]}"}"
      case "$trimmed" in
        ''|\#*) continue ;;
      esac
      case "$trimmed" in
        *uses:*) ;;
        *) continue ;;
      esac
      case "$trimmed" in
        -*)
          trimmed="${trimmed#-}"
          trimmed="${trimmed#"${trimmed%%[![:space:]]*}"}"
          ;;
      esac
      case "$trimmed" in
        uses:*) action="${trimmed#uses:}" ;;
        *) fail "workflow action is not pinned by full commit hash: ${line}" ;;
      esac
      action="${action#"${action%%[![:space:]]*}"}"
      action="${action%"${action##*[![:space:]]}"}"
      case "$action" in
        *" # "*) ;;
        *) fail "workflow action is not pinned by full commit hash: ${line}" ;;
      esac
      left="${action%% # *}"
      tag="${action#* # }"
      tag="${tag#"${tag%%[![:space:]]*}"}"
      tag="${tag%"${tag##*[![:space:]]}"}"
      hex="${left##*@}"
      owner="${left%@*}"
      [ "$owner" != "$left" ] || fail "workflow action is not pinned by full commit hash: ${line}"
      case "$owner" in
        */*) ;;
        *) fail "workflow action is not pinned by full commit hash: ${line}" ;;
      esac
      case "$owner" in
        *[[:space:]]*|*@*) fail "workflow action is not pinned by full commit hash: ${line}" ;;
      esac
      [ "${#hex}" -eq 40 ] || fail "workflow action is not pinned by full commit hash: ${line}"
      case "$hex" in
        *[!0-9a-fA-F]*) fail "workflow action is not pinned by full commit hash: ${line}" ;;
      esac
      [ -n "$tag" ] || fail "workflow action is not pinned by full commit hash: ${line}"
      case "$tag" in
        *[[:space:]]*) fail "workflow action is not pinned by full commit hash: ${line}" ;;
      esac
    done < "$f"
  done
}
# pin-check: end

step "workflow actions are pinned by full commit hash"
check_workflow_action_pins

step "crate names after -p in workflows are workspace packages"
python3 -I - <<'PY'
import json
import re
import subprocess
from pathlib import Path

try:
    metadata = subprocess.run(
        ["cargo", "metadata", "--offline", "--no-deps", "--format-version", "1"],
        capture_output=True, text=True, check=True,
    )
except (OSError, subprocess.CalledProcessError) as error:
    raise SystemExit(f"gate: ERROR: workflow crate names: cargo metadata failed: {error}") from error
packages = {package["name"] for package in json.loads(metadata.stdout)["packages"]}
wrong = []
for path in sorted(Path(".github/workflows").glob("*.yml")):
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not re.search(r"\bcargo\s", line):
            continue
        for crate in re.findall(r"(?:^|\s)-p\s+([A-Za-z0-9_-]+)", line):
            if crate not in packages:
                wrong.append(f"{path}:{number}: -p {crate}")
if wrong:
    for entry in wrong:
        print(f"gate: ERROR: workflow names a crate that is not in the workspace: {entry}")
    raise SystemExit(1)
print("workflow crate names: ok")
PY

step "workflow action pins: known-bad PyPI publish pin and sha shape"
python3 -I tools/check_action_pins.py --self-test

step "PyPI publish job of wheels.yml (standard-library check)"
python3 -I tools/check_pypi_publish.py --self-test

step "npm publish job of npm.yml (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflows name no retired macOS runner (standard-library check)"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "Python package version equals the crate version (standard-library check)"
python3 -I tools/check_versions.py --self-test
python3 -I tools/check_versions.py

step "release files: CITATION.cff and .zenodo.json"
# release-check: start
python3 -I - <<'PY'
import json
import re
from pathlib import Path

try:
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    metadata = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    # The seed CFF uses plain or JSON-quoted scalars for these top-level keys.
    fields = {}
    for key in ("cff-version", "title", "license"):
        matches = re.findall(rf"^{key}: *([^\n]+)$", citation, re.MULTILINE)
        if len(matches) != 1:
            raise ValueError(f"CITATION.cff requires one {key}")
        value = matches[0].strip()
        fields[key] = json.loads(value) if value.startswith('"') else value
    if fields["cff-version"] != "1.2.0" or not fields["title"]:
        raise ValueError("CITATION.cff requires cff-version 1.2.0 and a title")
    if fields["license"] != "MIT OR Apache-2.0":
        raise ValueError("CITATION.cff license must be MIT OR Apache-2.0")
    for key, value in re.findall(
        r'^\s*(?:-\s*)?(orcid|doi|date-released): *([^\n]*)$', citation, re.MULTILINE
    ):
        if value.strip() != '""':
            raise ValueError(f"CITATION.cff {key} must be absent or an empty string")
    if metadata["title"] != fields["title"]:
        raise ValueError("release titles must match")
    if metadata["license"] != "MIT OR Apache-2.0":
        raise ValueError(".zenodo.json license must be MIT OR Apache-2.0")
    for key in ("doi", "publication_date"):
        if metadata[key] != "":
            raise ValueError(f".zenodo.json {key} must be empty")
    creators = metadata["creators"]
    if not isinstance(creators, list) or not creators:
        raise ValueError(".zenodo.json requires creators")
    if any(creator["orcid"] != "" for creator in creators):
        raise ValueError(".zenodo.json creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    raise SystemExit(f"gate: ERROR: release files: {error}") from error
print("release files: ok")
PY
# release-check: end

step "crates.io package: file list and size"
# package-check: start
python3 -I - <<'PY'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
ALLOWED_DIRS = ("src/", "tests/", "examples/")
# Extra paths of the include list in Cargo.toml (none).
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    raise SystemExit(f"gate: ERROR: crates.io package: {message}")


try:
    result = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    fail(f"cargo package --list cannot run: {error}")
if result.returncode != 0:
    fail(f"cargo package --list failed (exit {result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = (path in ALLOWED or path.startswith(ALLOWED_DIRS)
               or any(path == extra or path.startswith(extra.rstrip("/") + "/") for extra in EXTRA))
    if not allowed:
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: ok, {len(paths)} files, archive {size} bytes")
PY
# package-check: end

step "crates.io package: tests run from the unpacked package, with no python3, node or git"
python3 -I - <<'PY'
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

LIB = "ricemath-descriptive-stats"
TOOLS = ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar")
STUBS = ("python3", "node", "git")


def fail(message):
    raise SystemExit(f"gate: ERROR: package test: {message}")


repo = Path.cwd().resolve()
package_dir = repo / "target" / "package"
for old in package_dir.glob(f"{LIB}-*.crate"):
    old.unlink()
packed = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if packed.returncode != 0:
    fail(f"cargo package failed: {packed.stderr.strip()}")
crates = sorted(package_dir.glob(f"{LIB}-*.crate"))
if len(crates) != 1:
    fail(f"expected exactly one .crate file, found {len(crates)}")
work = Path(tempfile.mkdtemp(prefix="package-test-"))
try:
    shutil.unpack_archive(str(crates[0]), str(work), "gztar")
    unpacked = [d for d in work.iterdir() if d.is_dir() and d.name.startswith(LIB + "-")]
    if len(unpacked) != 1:
        fail("the .crate file does not hold one folder")
    bin_dir = work / "bin"
    bin_dir.mkdir()
    search = os.environ.get("PATH", "")
    for name in TOOLS:
        found = shutil.which(name, path=search)
        if found is None:
            fail(f"required tool {name} is not on PATH")
        os.symlink(found, bin_dir / name)
    for name in STUBS:
        stub = bin_dir / name
        stub.write_text(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        stub.chmod(0o755)
    env = dict(os.environ)
    env["PATH"] = str(bin_dir)
    env["CARGO_TARGET_DIR"] = str(repo / "target" / "package-test")
    env["CARGO_NET_OFFLINE"] = "true"
    env.pop("RICEMATH_REPO_TESTS", None)
    cargo_dir = shutil.which("cargo", path=search)
    env.setdefault("HOME", str(Path.home()))
    # The unpacked files keep the times of the archive and the folder is new each time: drop the old
    # build of the crate itself so no test binary points to a folder that is gone.
    subprocess.run(
        [cargo_dir, "clean", "--offline", "-p", LIB], cwd=unpacked[0], env=env,
        capture_output=True, text=True, check=False,
    )
    run = subprocess.run(
        [cargo_dir, "test", "--offline"], cwd=unpacked[0], env=env,
        capture_output=True, text=True, check=False,
    )
    if run.returncode != 0:
        sys.stdout.write(run.stdout)
        sys.stderr.write(run.stderr)
        fail(f"cargo test failed in the unpacked package (exit {run.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "user pages: shared words and required content"
python3 -I tools/check_pages.py --self-test

step "third-party notices: NOTICE has the licence texts of the compiled crates (standard-library check)"
python3 -I tools/third_party_notices.py --check
python3 -I - <<'PY'
# The npm package (wasm/build-npm.sh, wasm/js/package.json) and the C archive (c-release.yml) ship NOTICE.
from pathlib import Path

ok = True
for path, needle in [
    ("wasm/build-npm.sh", "NOTICE"),
    ("wasm/js/package.json", '"NOTICE"'),
    (".github/workflows/c-release.yml", "NOTICE"),
    ("python/pyproject.toml", '"NOTICE"'),
]:
    if needle not in Path(path).read_text(encoding="utf-8"):
        print(f"notices: {path} does not ship NOTICE")
        ok = False
root, go = Path("NOTICE").read_bytes(), Path("go/NOTICE").read_bytes()
if root != go:
    print("notices: go/NOTICE differs from NOTICE")
    ok = False
raise SystemExit(0 if ok else 1)
PY

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user text: no plan row, task name or task name after Row or task (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches fixture replay"
REPORT_TEMP=$(mktemp)
cargo run --offline --locked $J --example validation_report -- "$REPORT_TEMP"
cmp "$REPORT_TEMP" docs/validation-report.json
cargo test --offline --locked $J --example validation_report

step "cargo clippy and cargo test with the feature simd (AVX2 kernels)"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd --test batch

step "cargo clippy and batch tests with the feature simd on ARM64 (NEON kernels)"
A64=aarch64-unknown-linux-gnu
if [ -d "$(rustc --print sysroot)/lib/rustlib/$A64/lib" ] \
  && command -v qemu-aarch64 >/dev/null 2>&1 && command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
  cargo clippy --offline --locked $J --all-targets --features simd --target "$A64" -- -D warnings
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J --features simd --test batch --target "$A64"
else
  echo "SKIPPED: qemu-aarch64"
fi

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || { echo "fixture copy differs: $f and tests/fixtures/$(basename "$f")"; exit 1; }
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
# A read-only default cache folder must not fail the gate: use a private one then.
if [ -z "${GOLANGCI_LINT_CACHE:-}" ] && ! mkdir -p "$HOME/.cache/golangci-lint/00" 2>/dev/null; then
  GOLANGCI_LINT_CACHE=$(mktemp -d); export GOLANGCI_LINT_CACHE
fi
(cd go && staticcheck ./...)
# Other gate runs on this machine can hold the golangci-lint lock; wait for it instead of failing.
# The default cache folder can be unwritable for this user; use a writable one.
if ! mkdir -p "${XDG_CACHE_HOME:-$HOME/.cache}/golangci-lint/00" 2>/dev/null; then export GOLANGCI_LINT_CACHE="${TMPDIR:-/tmp}/golangci-lint-cache-$(id -u)"; mkdir -p "$GOLANGCI_LINT_CACHE"; fi
(cd go && golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
git archive --format=tar HEAD go | tar -xf - -C "$tmp"
(
  cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/descriptive-stats
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff
)
rm -rf "$tmp"

step "Ada: build with warnings as errors, format, gnatcheck, gnatprove, AUnit tests (ada/)"
node --test ada/tests/gate.mjs
export RICEMATH_ADA_BUILD="$PWD/target/ada"
# gprls does not search the folder where the distribution installs aunit.gpr.
# gnatcheck lives in a folder that is not on the default PATH; use it when it exists. if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH; fi
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -q -j2 -P ada/ricemath_descriptive_stats.gpr
else
  echo "SKIPPED: gprbuild"
fi
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_descriptive_stats.gpr
else
  echo "SKIPPED: gnatformat"
fi
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck exits 1 and prints nothing when a rule is broken; its findings are in
  # gnatcheck.out in the object folder. Delete an old report first, so no old finding is shown.
  gnatcheck_out="$RICEMATH_ADA_BUILD/obj/gnatcheck.out"
  rm -f "$gnatcheck_out"
  gnatcheck_log=$(mktemp)
  if ! gnatcheck -q -P ada/ricemath_descriptive_stats.gpr -rules -from="$PWD/ada/gnatcheck.rules" >"$gnatcheck_log" 2>&1; then
    findings=""
    if [ -f "$gnatcheck_out" ]; then
      findings=$(grep -E '^[^[:space:]:]+:[0-9]+:[0-9]+:' "$gnatcheck_out" || true)
    fi
    if [ -n "$findings" ]; then
      printf 'gate: gnatcheck findings (from %s):\n%s\n' "$gnatcheck_out" "$findings" >&2
    else
      printf 'gate: gnatcheck found no source line; it looked for %s\n' "$gnatcheck_out" >&2
      cat "$gnatcheck_log" >&2
    fi
    rm -f "$gnatcheck_log"
    fail "gnatcheck found rule violations (see the findings above)"
  fi
  rm -f "$gnatcheck_log"
else
  echo "SKIPPED: gnatcheck"
fi
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_descriptive_stats.gpr --level=2 -j2 --report=fail
else
  echo "SKIPPED: gnatprove"
fi
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "gate: ERROR: the AUnit step needs gprbuild, and gprbuild is missing" >&2
  exit 1
elif ! gprls -P aunit >/dev/null 2>&1; then
  echo "gate: ERROR: the AUnit step needs the AUnit project aunit.gpr, and AUnit is missing from GPR_PROJECT_PATH" >&2
  exit 1
else
  rm -rf "$RICEMATH_ADA_BUILD/tests-obj" "$RICEMATH_ADA_BUILD/tests-bin"
  mkdir -p "$RICEMATH_ADA_BUILD"
  cat > "$RICEMATH_ADA_BUILD/tests.gpr" <<GPR
with "aunit";
project Tests is
   for Source_Dirs use ("$PWD/ada/tests", "$PWD/ada/src");
   for Object_Dir use "$RICEMATH_ADA_BUILD/tests-obj";
   for Exec_Dir use "$RICEMATH_ADA_BUILD/tests-bin";
   for Main use ("run_tests.adb");
   package Compiler is
      for Default_Switches ("Ada") use
        ("-gnat2022", "-gnatwa", "-gnatwe", "-gnata", "-gnatVa", "-gnatVF",
         "-ffp-contract=off", "-O1");
   end Compiler;
end Tests;
GPR
  gprbuild -q -j2 -p -P "$RICEMATH_ADA_BUILD/tests.gpr"
  # Run from the repository root; set -e keeps the exit status of the test program.
  "$RICEMATH_ADA_BUILD/tests-bin/run_tests"
fi
unset RICEMATH_ADA_BUILD

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-descriptive-stats-capi
mkdir -p target/capi
step "Fortran: build and run all tests of fortran/ against the C library (fpm)"
bash fortran/test/run.sh
step "COBOL: build and run all tests of cobol/ against the C library (cobc)"
bash cobol/run-tests.sh
step "C library: header names equal the exported symbols"
grep -oE 'rm_stats_[a-z0-9_]+\(' capi/include/ricemath_descriptive_stats.h | tr -d '(' | sort > target/capi/declared.txt
nm -D --defined-only target/release/libricemath_descriptive_stats_capi.so | awk '{print $NF}' | grep '^rm_stats_' | sort > target/capi/exported.txt
diff -u target/capi/declared.txt target/capi/exported.txt
step "C library: header is valid C99 and C++11"
echo '#include "capi/include/ricemath_descriptive_stats.h"' > target/capi/check.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I . -fsyntax-only -x c target/capi/check.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I . -fsyntax-only -x c++ target/capi/check.c
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_descriptive_stats_capi -Wl,-rpath,"$PWD/target/release" -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example-expected.txt
test -s target/capi/example-expected.txt
target/capi/example-static > target/capi/example-static.txt
target/capi/example-shared > target/capi/example-shared.txt
diff -u target/capi/example-expected.txt target/capi/example-static.txt
diff -u target/capi/example-expected.txt target/capi/example-shared.txt


step "Java: required JDK, strict compilation, replay and documentation"
require_tool javac
require_tool java
require_tool javadoc
mkdir -p target/java/classes target/java/doc
javac --release 22 -Xlint:all -Werror -parameters -d target/java/classes $(find java/src -name '*.java' | sort)
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" -cp target/java/classes com.ricemath.descriptivestats.BindingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" -cp target/java/classes com.ricemath.descriptivestats.HypothesisTest
cc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/reference.c -L target/release -lricemath_descriptive_stats_capi -Wl,-rpath,"$PWD/target/release" -o target/java/reference
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" -cp target/java/classes com.ricemath.descriptivestats.AdditionalTest
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" -cp target/java/classes com.ricemath.descriptivestats.SampleTest
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" -cp target/java/classes com.ricemath.descriptivestats.RatioTest
javadoc --release 22 -quiet -Xdoclint:all -Werror -d target/java/doc $(find java/src/main/java -name '*.java' | sort)
java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.descriptivestats.LoaderTest
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" -cp target/java/classes com.ricemath.descriptivestats.StreamingTest
java --enable-native-access=ALL-UNNAMED -Dricemath.descriptive-stats.lib="$PWD/target/release/libricemath_descriptive_stats_capi.so" -cp target/java/classes com.ricemath.descriptivestats.QuantileTest
case "$(uname -s)" in Linux) java_os=linux ;; Darwin) java_os=macos ;; *) java_os=windows ;; esac
case "$(uname -m)" in x86_64|amd64) java_arch=x86_64 ;; *) java_arch=aarch64 ;; esac
rm -f target/java/ricemath.jar
bash java/build-jar.sh target/java/ricemath.jar target/java/classes "$java_os-$java_arch=$PWD/target/release/libricemath_descriptive_stats_capi.so"
jar tf target/java/ricemath.jar > target/java/ricemath-jar-list.txt
grep -q "^native/$java_os-$java_arch/libricemath_descriptive_stats_capi.so$" target/java/ricemath-jar-list.txt
env -u RICEMATH_DESCRIPTIVE_STATS_LIB java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath.jar com.ricemath.descriptivestats.BindingTest
env -u RICEMATH_DESCRIPTIVE_STATS_LIB java --enable-native-access=ALL-UNNAMED -cp target/java/ricemath.jar com.ricemath.descriptivestats.AdditionalTest
java -cp target/java/classes com.ricemath.descriptivestats.PomCheck java/pom.xml Cargo.toml
# maven.yml: only a v* tag publishes, the publish job has its environment, no uses: line names another repository's workflow
grep -q "startsWith(github.ref, 'refs/tags/v')" .github/workflows/maven.yml
grep -q 'environment: maven-central' .github/workflows/maven.yml
! grep -E 'uses: *ricemath/' .github/workflows/maven.yml

step "C#: required .NET SDK, strict build, format, replay tests (csharp/)"
# Named steps never skip a missing tool.
require_tool dotnet
dotnet restore csharp/src/RiceMath.DescriptiveStats.csproj --configfile csharp/nuget.config
dotnet restore csharp/tests/RiceMath.DescriptiveStats.Tests.csproj --configfile csharp/nuget.config
dotnet build csharp/tests/RiceMath.DescriptiveStats.Tests.csproj --no-restore -warnaserror
dotnet format csharp/src/RiceMath.DescriptiveStats.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.DescriptiveStats.Tests.csproj --verify-no-changes --no-restore
RICEMATH_DESCRIPTIVE_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" dotnet target/csharp/bin/RiceMath.DescriptiveStats.Tests/Debug/net10.0/RiceMath.DescriptiveStats.Tests.dll
missing_out=$(env -u RICEMATH_DESCRIPTIVE_STATS_LIB dotnet target/csharp/bin/RiceMath.DescriptiveStats.Tests/Debug/net10.0/RiceMath.DescriptiveStats.Tests.dll 2>&1 || true)
case "$missing_out" in *RICEMATH_DESCRIPTIVE_STATS_LIB*) ;; *) fail "C#: a missing library must name the variable" ;; esac

step "C#: NuGet package for this platform, metadata, and the replay run against the package"
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
test -n "$cs_version" || fail "C#: no version in Cargo.toml"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) cs_rid=linux-x64; cs_lib=libricemath_descriptive_stats_capi.so ;;
  Linux-aarch64|Linux-arm64) cs_rid=linux-arm64; cs_lib=libricemath_descriptive_stats_capi.so ;;
  Darwin-x86_64) cs_rid=osx-x64; cs_lib=libricemath_descriptive_stats_capi.dylib ;;
  Darwin-arm64) cs_rid=osx-arm64; cs_lib=libricemath_descriptive_stats_capi.dylib ;;
  *) fail "C#: this platform has no package runtime id" ;;
esac
rm -rf target/csharp/stage target/csharp/pkg target/csharp/packages
mkdir -p "target/csharp/stage/$cs_rid/native" target/csharp/pkg
cp "target/release/$cs_lib" "target/csharp/stage/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.DescriptiveStats.csproj -c Release -warnaserror -p:NativeStage="$PWD/target/csharp/stage" -o target/csharp/pkg
cs_package="target/csharp/pkg/RiceMath.DescriptiveStats.$cs_version.nupkg"
test -f "$cs_package" || fail "C#: the package version must equal the version of Cargo.toml ($cs_version)"
python3 -I - "$cs_package" "$cs_version" "$cs_rid" "$cs_lib" <<'PY'
import re, sys, zipfile
path, version, rid, lib = sys.argv[1:5]
z = zipfile.ZipFile(path)
names = z.namelist()
nuspec = z.read(next(n for n in names if n.endswith('.nuspec'))).decode()
def one(tag):
    m = re.search(r'<%s[^>]*>([^<]*)</%s>' % (tag, tag), nuspec)
    return m.group(1) if m else None
assert one('id') == 'RiceMath.DescriptiveStats', 'package id'
assert one('version') == version, 'package version %r is not %r' % (one('version'), version)
assert one('license') == 'MIT OR Apache-2.0', 'licence expression'
assert one('readme') == 'README.md' and 'README.md' in names, 'readme'
assert 'https://ricemath.com' in nuspec, 'project url'
assert re.search(r'<repository[^>]*url="https://github.com/ricemath/', nuspec), 'repository url'
assert 'runtimes/%s/native/%s' % (rid, lib) in names, 'native library in the package'
assert '<dependency ' not in nuspec, 'the package has a dependency'
assert any(n.endswith('.xml') and n.startswith('lib/') for n in names), 'XML documentation'
PY
dotnet restore csharp/package-tests/RiceMath.DescriptiveStats.PackageTests.csproj --configfile csharp/nuget.config -p:RiceMathVersion="$cs_version" -p:RestoreSources="$PWD/target/csharp/pkg" -p:RestorePackagesPath="$PWD/target/csharp/packages"
dotnet build csharp/package-tests/RiceMath.DescriptiveStats.PackageTests.csproj --no-restore -warnaserror -p:RiceMathVersion="$cs_version"
env -u RICEMATH_DESCRIPTIVE_STATS_LIB dotnet target/csharp/bin/RiceMath.DescriptiveStats.PackageTests/Debug/net10.0/RiceMath.DescriptiveStats.PackageTests.dll
# nuget.yml: only a v* tag publishes, the publish job has its environment, no uses: line names another repository's workflow, each action has a full commit id
grep -q "startsWith(github.ref, 'refs/tags/v')" .github/workflows/nuget.yml
grep -q 'environment: nuget' .github/workflows/nuget.yml
! grep -E 'uses: *ricemath/' .github/workflows/nuget.yml
! grep -E '^ *- *uses:|^ *uses:' .github/workflows/nuget.yml | grep -vE '@[0-9a-f]{40}( |$)'

step "R: package r/ builds, installs and passes testthat"
# Named steps never skip a missing tool.
require_tool R
require_tool Rscript
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
bash r/run-tests.sh

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-descriptive-stats-wasm
# The npm script copies one wasm file; it must be the file that this build made.
npm_wasm=$(sed -n 's|^cp \(target/wasm32-unknown-unknown/release/[^ ]*\.wasm\) .*|\1|p' wasm/build-npm.sh)
[ -n "$npm_wasm" ] || fail "wasm/build-npm.sh has no cp line for the wasm module"
[ -f "$npm_wasm" ] || fail "wasm/build-npm.sh copies $npm_wasm, which the wasm build did not make"
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm target/wasm/ricemath_descriptive_stats_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-descriptive-stats-wasm --example fixture_results -- all > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm target/wasm/fixture_results.tsv
node wasm/tests/sample-tests.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm
node wasm/tests/ratio.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm
node wasm/tests/whole.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm
node wasm/tests/inference.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm
node wasm/tests/streaming.mjs
node wasm/tests/streaming_quantiles.mjs
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
node wasm/js/example.mjs target/wasm/ricemath_descriptive_stats_wasm.wasm > target/wasm/example-actual.txt
diff -u target/wasm/example-expected.txt target/wasm/example-actual.txt

step "Excel add-in: Node tests of excel/ with the wasm build (a missing tool is an error)"
command -v node >/dev/null 2>&1 || fail "node is not installed; the tests of excel/ cannot run"
test -f target/wasm/ricemath_descriptive_stats_wasm.wasm || fail "the wasm build is missing; the tests of excel/ need it"
RICEMATH_STATS_RESULTS="$PWD/target/wasm/fixture_results.tsv" RICEMATH_STATS_WASM="$PWD/target/wasm/ricemath_descriptive_stats_wasm.wasm" node --test excel/tests/*.test.ts

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: pyo3 package python/pyo3 (own workspace): fmt, clippy, build"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline $J --release --manifest-path python/pyo3/Cargo.toml
PYO3_LIB="$PWD/python/pyo3/target/release/lib_native_pyo3.so"
test -f "$PYO3_LIB" || fail "pyo3 step: $PYO3_LIB was not built"
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-descriptive-stats-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_STATS_PYO3_LIB="$PYO3_LIB" RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" RICEMATH_STATS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: every public name of pyrmathstats has a complete type (pyright --verifytypes)"
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is not installed (the type-completeness step cannot run)"
PYTHONPATH=python pyright --verifytypes pyrmathstats --ignoreexternal || fail "pyrmathstats: public names without a complete type"
step "Python: first-steps notebook is current and its stored outputs agree"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" python3 tools/gen_notebook.py --check
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" python3 tools/check_notebook.py
step "Python: wheel build with maturin (pyo3 abi3), install and replay"
# Named steps never skip a missing tool (gate-prerequisites.mjs), so maturin is required.
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is missing"
{
  WHEEL_ROOT=$PWD
  rm -rf target/wheels target/wheel-venv python/pyrmathstats/_lib
  # The ctypes layer: the C library of capi/ goes into pyrmathstats/_lib/ (ignored by git).
  mkdir -p python/pyrmathstats/_lib
  cp target/release/libricemath_descriptive_stats_capi.so python/pyrmathstats/_lib/
  bash tools/python/stage_licences.sh
  # Run in python/: maturin reads [tool.maturin] of python/pyproject.toml.
  (cd python && CARGO_NET_OFFLINE=true nice -n 10 maturin build -q --release --offline --locked $J \
    --compatibility linux --interpreter python3 --out ../target/wheels)
  rm -rf python/pyrmathstats/_lib
  mapfile -t WHEELS < <(find target/wheels -type f)
  [ "${#WHEELS[@]}" -eq 1 ] || fail "wheel step: expected one wheel, found ${#WHEELS[@]}: ${WHEELS[*]}"
  case "${WHEELS[0]##*/}" in
    pyrmathstats-0.1.2-cp311-abi3-*.whl) echo "wheel: ${WHEELS[0]} is an abi3 platform wheel" ;;
    *) fail "wheel step: ${WHEELS[0]} is not pyrmathstats-0.1.2-cp311-abi3-<platform>.whl" ;;
  esac
  # The wheel carries the licence files and NOTICE, equal to the root files.
  python3 -I - "${WHEELS[0]}" <<'PY'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = wheel.namelist()
    for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        found = [n for n in names if n.rsplit("/", 1)[-1] == name and ".dist-info/" in n]
        assert len(found) == 1, f"wheel: {name} in .dist-info: {found}"
        with open(name, "rb") as root:
            assert wheel.read(found[0]) == root.read(), f"wheel: {name} differs from the root file"
print("wheel: LICENSE-MIT, LICENSE-APACHE and NOTICE equal the root files")
PY
  # The same check of the licence files for every wheel of target/wheels (tools/python/check_wheel_licences.py).
  python3 -I tools/python/check_wheel_licences.py target/wheels
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "${WHEELS[0]}"
  # Run outside python/ with no library path and no PYTHONPATH: only the installed wheel can load.
  (cd target/wheel-venv && env -u RICEMATH_STATS_LIB -u RICEMATH_STATS_PYO3_LIB -u PYTHONPATH \
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_STATS_WHEEL="$WHEEL_ROOT/${WHEELS[0]}" \
    RICEMATH_STATS_RESULTS="$WHEEL_ROOT/target/python/fixture_results.tsv" \
    bin/python -m pytest -q -p no:cacheprovider "$WHEEL_ROOT/python/tests/test_replay.py" \
    "$WHEEL_ROOT/python/tests/test_pyo3_wheel.py")
}

step "Python: source package (sdist), keep.rs check, install with no built C library, free-threaded check"
python3 -I tools/gen_keep.py --check
{
  SDIST_DIR=target/sdist
  rm -rf "$SDIST_DIR" target/sdist-env
  mkdir -p "$SDIST_DIR"
  # The licence files come from the repository root: maturin adds them itself, so drop the copies of the wheel step.
  rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
  (cd python && CARGO_NET_OFFLINE=true maturin sdist --out ../"$SDIST_DIR")
  python3 -I - "$SDIST_DIR" <<'PY'
import sys
import tarfile
from pathlib import Path

archives = list(Path(sys.argv[1]).glob("*.tar.gz"))
assert len(archives) == 1, f"expected one source package, found {archives}"
with tarfile.open(archives[0]) as tar:
    names = [m.name.split("/", 1)[1] for m in tar.getmembers() if "/" in m.name]
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not bad, f"built files in the source package: {bad}"
need = ["Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs",
        "capi/src/lib.rs", "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs", "python/pyo3/Cargo.lock"]
missing = [n for n in need if n not in names]
assert not missing, f"missing from the source package: {missing}"
print("source package:", len(names), "files, no built library")
PY
  sdist_start=$SECONDS
  bash tools/python/sdist_install_check.sh "$SDIST_DIR" target/python/fixture_results.tsv
  [ $((SECONDS - sdist_start)) -lt 120 ] || fail "sdist install check took more than 2 minutes"
  cargo check --offline --no-default-features --features free-threaded --manifest-path python/pyo3/Cargo.toml
}

mapfile -d '' -t PERL_FILES < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0 | sort -z)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  if out=$(perl -Iperl/lib -c "$f" 2>&1); then
    printf '%s\n' "$out"
  else
    printf '%s\n' "$out"
    exit 1
  fi
  if [[ "$f" == *.pm ]]; then
    if ! out=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$out"
      exit 1
    fi
    printf '%s\n' "$out"
    if printf '%s\n' "$out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/##\s*no\s+critic\b/ &&
      !/##\s*no\s+critic\s+\([A-Za-z]\w*(?:::\w+)+(?:\s*,\s*[A-Za-z]\w*(?:::\w+)+)*\)\s+--\s+\S/) {
    die "$ARGV:$.: lint exception needs a named policy and -- reason\n";
  }
' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-descriptive-stats-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-descriptive-stats-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" RICEMATH_STATS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test"
python3 - <<'PYTHON'
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

# The package is built once per pass: with no C library, and with the library of target/release.
# Each pass unpacks the package outside the repository and runs make test there.
root = Path.cwd()
names = ("libricemath_descriptive_stats_capi.so", "libricemath_descriptive_stats_capi.dylib",
         "ricemath_descriptive_stats_capi.dll", "libricemath_descriptive_stats_capi.dll")
library = next(path for name in names if (path := root / "target/release" / name).is_file())
base = {key: value for key, value in os.environ.items()
        if not (key.startswith("RICEMATH_") and (key.endswith("_RESULTS") or key == "RICEMATH_STATS_LIB"))}
reason = "C library not present"
passes = (("no C library", base), ("with the C library", dict(base, RICEMATH_STATS_LIB=str(library))))
for label, env in passes:
    print(f"CPAN package, {label}")
    with tempfile.TemporaryDirectory(prefix="stats-cpan-", dir="/tmp") as build_dir, \
            tempfile.TemporaryDirectory(prefix="stats-cpan-test-", dir="/tmp") as test_dir:
        build = Path(build_dir) / "perl"
        shutil.copytree(root / "perl", build)
        for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
            subprocess.run(command, cwd=build, env=env, check=True, timeout=55)
        archive = build / "Math-RiceMath-Stats-v0.1.2.tar.gz"
        with tarfile.open(archive) as package:
            package.extractall(test_dir, filter="data")
        unpacked = Path(test_dir) / "Math-RiceMath-Stats-v0.1.2"
        for command in (["perl", "Makefile.PL"], ["make"]):
            subprocess.run(command, cwd=unpacked, env=env, check=True, timeout=55)
        result = subprocess.run(["make", "test"], cwd=unpacked, env=env, capture_output=True,
                                text=True, timeout=120)
        output = result.stdout + result.stderr
        if result.returncode:
            print(output)
            raise SystemExit(f"make test failed {label}")
        skipped = output.count(reason)
        print(f"make test passed {label}; tests skipped for '{reason}': {skipped}")
        if env is not base and skipped:
            print(output)
            raise SystemExit("with the C library no test may be skipped for the missing library")
PYTHON

matlab_start=$SECONDS
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
python3 -I tools/matlab/gen_streaming.py --check || fail "matlab/generated/ricemath_streaming_table.h is out of date"

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -v 'mh:ignore_style -- .\+'; then
  echo "mh:ignore_style needs ' -- <reason>'"; exit 1
fi
if grep -rn 'pragma Justify' matlab --include='*.m' | grep -v 'pragma Justify(mh_metric, "[^"]\+", "[^"]\+")'; then
  echo "pragma Justify needs a reason"; exit 1
fi
for mh_tool in mh_style mh_lint; do "$mh_tool" matlab; done
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_OCT="$(mkoctfile -p OCTINCLUDEDIR)"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$M_OCT" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_OCT"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-descriptive-stats-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_descriptive_stats_mex.mex
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/ricemath_streaming_mex.c target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_streaming_mex.mex
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/ricemath_quantiles_mex.c target/release/libricemath_descriptive_stats_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_quantiles_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-descriptive-stats-wasm --example fixture_results -- all > target/matlab/fixture_results.tsv
RICEMATH_STATS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - matlab_start)) seconds"

xll_start=$SECONDS
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
# Prints the reason an XLL step cannot run (nothing when it can): a missing compiler, Rust target or tool.
xll_missing() {
  local tool installed
  for tool in "$XLL_CC" "$@"; do
    command -v "$tool" >/dev/null 2>&1 || { printf '%s is not installed' "$tool"; return 0; }
  done
  installed=$(rustup target list --installed 2>/dev/null || true)
  case $'\n'"$installed"$'\n' in
    *$'\n'"$XLL_TARGET"$'\n'*) ;;
    *) printf 'Rust target %s is not installed' "$XLL_TARGET" ;;
  esac
}

step "XLL: capi static library (windows-gnu)"
xll_why=$(xll_missing)
if [ -n "$xll_why" ]; then echo "SKIPPED: $xll_why"
else cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-descriptive-stats-capi; fi

step "XLL: cross build with -Werror"
if [ -n "$xll_why" ]; then echo "SKIPPED: $xll_why"
else
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-descriptive-stats-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_descriptive_stats_capi.a"
  # shellcheck disable=SC2086
  "$XLL_CC" $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_descriptive_stats.xll
  # shellcheck disable=SC2086
  "$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/missing.c excel-xll/tests/replay.c excel-xll/tests/limits.c excel-xll/tests/ratio.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi

step "XLL: clang-tidy and cppcheck"
xll_why=$(xll_missing clang-tidy cppcheck)
if [ -n "$xll_why" ]; then echo "SKIPPED: $xll_why"
else
  XLL_INCLUDE=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
  clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/missing.c excel-xll/tests/replay.c excel-xll/tests/limits.c excel-xll/tests/ratio.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
  cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/missing.c excel-xll/tests/replay.c excel-xll/tests/limits.c excel-xll/tests/ratio.c
fi

step "XLL: UDF harness under wine"
xll_why=$(xll_missing wine)
if [ -n "$xll_why" ]; then echo "SKIPPED: $xll_why"
else
  cargo run --offline --locked $J --quiet -p ricemath-descriptive-stats-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_descriptive_stats.xll target/xll/fixture_results.tsv tests/fixtures
fi
printf 'XLL steps: %s seconds\n' "$((SECONDS - xll_start))"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
