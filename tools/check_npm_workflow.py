"""Gate check of .github/workflows/npm.yml (standard library only).

Plain text parse, no YAML library: python3 -I tools/check_npm_workflow.py [FILE] [--self-test].
Each failure names the file, the line and the rule.
"""

import re
import sys
from pathlib import Path

DEFAULT = Path(".github/workflows/npm.yml")
TAGS_OK = re.compile(r"""^\s*tags:\s*\[\s*['"]npm-v\*['"]\s*\]\s*$""")
TAGS_ANY = re.compile(r"^\s*tags:")
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
PUBLISH = re.compile(r"\bnpm publish\b")
PIN = re.compile(r"^\s*-?\s*uses: +[^@\s]+/[^@\s]+@[0-9a-f]{40} # \S+\s*$")
USES = re.compile(r"^\s*-?\s*uses:")
TAG_CHECK = re.compile(r"""GITHUB_REF_NAME.*npm-v\$\{version\}|npm-v\$\{version\}.*GITHUB_REF_NAME""")

GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - name: Check the tag against the package version
        if: github.ref_type == 'tag'
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "${GITHUB_REF_NAME}" != "npm-v${version}" ]; then exit 1; fi
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Dry run of the publish (manual run only)
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Check the tag against the package version
        run: |
          version=$(node -p "require('./wasm/js/package.json').version")
          if [ "${GITHUB_REF_NAME}" != "npm-v${version}" ]; then exit 1; fi
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def job_of(lines: list[str], index: int) -> tuple[int, int]:
    """Return the first and last line index (0-based) of the job holding line `index`."""
    start = 0
    for i in range(index, -1, -1):
        if JOB_HEADER.match(lines[i]):
            start = i
            break
    end = len(lines)
    for i in range(start + 1, len(lines)):
        if JOB_HEADER.match(lines[i]):
            end = i
            break
    return start, end


def check(text: str) -> list[str]:
    """Return one message per failed rule, each naming the line."""
    errors: list[str] = []
    lines = text.splitlines()

    if not any(line.strip() == "workflow_dispatch:" for line in lines):
        errors.append("trigger: workflow_dispatch is missing")
    tag_lines = [n for n, line in enumerate(lines, 1) if TAGS_ANY.match(line)]
    if not tag_lines:
        errors.append("tag pattern: no push tags line; the tag pattern must be npm-v*")
    for n in tag_lines:
        if not TAGS_OK.match(lines[n - 1]):
            errors.append(f"tag pattern: line {n} is not npm-v*")

    if not TAG_CHECK.search(text) or "wasm/js/package.json" not in text:
        errors.append("tag/version check: no step compares GITHUB_REF_NAME with npm-v + the package.json version")

    for n, line in enumerate(lines, 1):
        if USES.match(line) and not PIN.match(line):
            errors.append(f"action pin: line {n} is not pinned by a 40-character sha with a version comment")
        if PUBLISH.search(line) and "--dry-run" not in line:
            start, end = job_of(lines, n - 1)
            block = lines[start:end]
            if not any(b.strip() == "environment: npm" for b in block):
                errors.append(f"publish: line {n} runs npm publish without environment: npm")
            conditions = [b for b in block if b.strip().startswith("if:")]
            ok = any(
                "github.ref_type == 'tag'" in c and "startsWith(github.ref_name, 'npm-v')" in c
                for c in conditions
            )
            if not ok:
                errors.append(
                    f"publish: line {n} runs npm publish without a tag-only condition; it can run on workflow_dispatch"
                )
    return errors


def self_test() -> None:
    """Check each failure case and the good file; stop with an error on any mismatch."""
    cases = [
        ("dispatch publish", GOOD.replace("npm publish --dry-run --access public", "npm publish --access public"), "workflow_dispatch"),
        ("no environment", GOOD.replace("    environment: npm\n", ""), "environment: npm"),
        ("tag pattern", GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "npm-v*"),
        ("no tag check", GOOD.replace('"npm-v${version}"', '"x"'), "tag/version check"),
        ("unpinned action", GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2", "actions/checkout@v4"), "action pin"),
        ("publish without tag condition", GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""), "tag-only condition"),
    ]
    for label, text, expected in cases:
        errors = check(text)
        if not any(expected in e for e in errors):
            raise SystemExit(f"self-test: {label}: expected a failure with {expected!r}, got {errors}")
    good = check(GOOD)
    if good:
        raise SystemExit(f"self-test: good file failed: {good}")
    print("self-test: npm workflow check OK")


def main(argv: list[str]) -> None:
    """Run the self-test or check one workflow file."""
    if "--self-test" in argv:
        self_test()
        return
    path = Path(argv[0]) if argv else DEFAULT
    errors = check(path.read_text(encoding="utf-8"))
    if errors:
        for error in errors:
            print(f"npm workflow: {path}: {error}", file=sys.stderr)
        raise SystemExit(1)
    print(f"npm workflow: {path} OK")


if __name__ == "__main__":
    main(sys.argv[1:])
