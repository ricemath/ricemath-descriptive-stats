"""Gate check of .github/workflows/wheels.yml: the PyPI publish job (standard library only).

Plain text parse, no YAML library. Run as: python3 -I tools/check_pypi_publish.py [--self-test]
"""

import re
import sys
from pathlib import Path

WORKFLOW = Path(".github/workflows/wheels.yml")
PIN = re.compile(r"^uses: +[^@\s]+/[^@\s]+@[0-9a-f]{40} # \S+$")


def fail(message):
    raise SystemExit(f"gate: ERROR: pypi publish: {message}")


def job_block(text, name):
    """Return the lines of the job `name` (from its header to the next job header)."""
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        if line == f"  {name}:":
            start = index
        elif start is not None and re.match(r"^  (#|[A-Za-z0-9_-]+:)", line):
            return lines[start:index]
    if start is None:
        return None
    return lines[start:]


def check(text):
    lines = text.splitlines()
    triggers = re.findall(r'tags: \["([^"]*)"\]', text)
    if triggers != ["py-v*"]:
        fail(f"push tags must be exactly py-v*, found {triggers}")
    if "workflow_dispatch:" not in text:
        fail("workflow_dispatch trigger is missing")
    if re.search(r'"v\*"', text):
        fail("a v* tag trigger is still present")
    publish = job_block(text, "publish")
    if publish is None:
        fail("job publish is missing")
    body = "\n".join(publish)
    if not re.search(r"^    needs: wheels$", body, re.MULTILINE):
        fail("job publish must need the build job wheels")
    if "refs/tags/py-v" not in body:
        fail("job publish must run only on a py-v tag")
    if not re.search(r"^      name: pypi$", body, re.MULTILINE):
        fail("job publish must use environment pypi")
    if "url: https://pypi.org/p/pyrmathstats" not in body:
        fail("environment url must be https://pypi.org/p/pyrmathstats")
    if "pypa/gh-action-pypi-publish@" not in body or "packages-dir: dist" not in body:
        fail("job publish must publish with pypa/gh-action-pypi-publish and packages-dir: dist")
    if "python/pyproject.toml" not in body:
        fail("job publish must check the version in python/pyproject.toml")
    for other in ("wheels",):
        other_block = job_block(text, other)
        if other_block is None or "id-token" in "\n".join(other_block):
            fail(f"job {other} must not have id-token")
    if text.count("id-token: write") != 1 or "id-token: write" not in body:
        fail("id-token: write must appear only in job publish")
    for line in lines:
        stripped = line.strip()
        if stripped.startswith("- "):
            stripped = stripped[2:].strip()
        if stripped.startswith("uses:") and not PIN.match(stripped):
            fail(f"action is not pinned by a 40-hex commit with a version comment: {line}")


def self_test(text):
    cases = {
        "without publish job": text.replace("  publish:\n", "  publish-x:\n", 1),
        "unpinned action": text.replace("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "actions/checkout@v7", 1),
        "v* trigger": text.replace('tags: ["py-v*"]', 'tags: ["v*"]', 1),
        "id-token in build job": text.replace("permissions:\n  contents: read", "permissions:\n  id-token: write\n  contents: read", 1),
    }
    for label, mutated in cases.items():
        try:
            check(mutated)
        except SystemExit:
            continue
        fail(f"self-test: a wheels.yml {label} passed the check")
    print("pypi publish self-test: ok")


def main(argv):
    text = WORKFLOW.read_text(encoding="utf-8")
    check(text)
    if "--self-test" in argv:
        self_test(text)
    print("pypi publish: ok")


if __name__ == "__main__":
    main(sys.argv[1:])
