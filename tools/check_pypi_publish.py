"""Gate check of the PyPI publish job of .github/workflows/wheels.yml (standard library only).

Plain text parse, no YAML library: python3 -I tools/check_pypi_publish.py [--self-test].
"""

import re
import sys
from pathlib import Path
from typing import NoReturn

WORKFLOW = Path(".github/workflows/wheels.yml")
PIN = re.compile(r"^uses: +[^@\s]+/[^@\s]+@[0-9a-f]{40} # \S+$")
JOB_HEADER = re.compile(r"^  (#|[A-Za-z0-9_-]+:)")
UBUNTU = re.compile(r"\bubuntu-[A-Za-z0-9.-]*[A-Za-z0-9]")
# `container: off` of maturin-action turns the manylinux container off too.
OFF_KEY = re.compile(r"""^[ -]*(manylinux|container): *(["']?)off\2 *$""", re.MULTILINE)
LINUX_TAG_ARG = re.compile(r"""--(?:compatibility|manylinux)[ =]+["']?(?:linux|off)\b""")


def fail(message: str) -> NoReturn:
    """Stop the gate with one line naming the fault."""
    msg = f"gate: ERROR: pypi publish: {message}"
    raise SystemExit(msg)


def job_block(text: str, name: str) -> list[str] | None:
    """Return the lines of job `name`, from its header to the next job header."""
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        if start is None:
            if line == f"  {name}:":
                start = index
        elif JOB_HEADER.match(line):
            return lines[start:index]
    return None if start is None else lines[start:]


def check_triggers(text: str) -> None:
    """Check that the push trigger is py-v* only, with workflow_dispatch."""
    triggers = re.findall(r'tags: \["([^"]*)"\]', text)
    if triggers != ["py-v*"]:
        fail(f"push tags must be exactly py-v*, found {triggers}")
    if "workflow_dispatch:" not in text:
        fail("workflow_dispatch trigger is missing")


def check_publish_job(text: str) -> None:
    """Job publish needs the build job, gates on the tag, and publishes to pypi."""
    publish = job_block(text, "publish")
    if publish is None:
        fail("job publish is missing")
    body = "\n".join(publish)
    checks = [
        (r"^    needs: wheels$", "job publish must need the build job wheels"),
        (r"^      name: pypi$", "job publish must use environment pypi"),
        (r"^\s+url: https://pypi\.org/p/pyrmathstats$", "environment url must name pyrmathstats"),
        (r"^\s+id-token: write$", "job publish must have id-token: write"),
        (r"^\s+packages-dir: dist$", "job publish must set packages-dir: dist"),
    ]
    for pattern, message in checks:
        if not re.search(pattern, body, re.MULTILINE):
            fail(message)
    for needle in ("refs/tags/py-v", "pypa/gh-action-pypi-publish@", "python/pyproject.toml"):
        if needle not in body:
            fail(f"job publish must contain {needle}")


def check_permissions(text: str) -> None:
    """id-token: write appears in job publish only; the build job has no id-token."""
    build = job_block(text, "wheels")
    if build is None or "id-token" in "\n".join(build):
        fail("job wheels must not have id-token")
    if text.count("id-token: write") != 1:
        fail("id-token: write must appear only in job publish")


def check_pins(text: str) -> None:
    """Every uses line is pinned to a 40-hex commit with a version comment."""
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("- "):
            stripped = stripped[2:].strip()
        if stripped.startswith("uses:") and not PIN.match(stripped):
            fail(f"action is not pinned by a 40-hex commit with a version comment: {line}")


def check(text: str) -> None:
    """Run every check of the publish job on the text of wheels.yml."""
    check_triggers(text)
    check_publish_job(text)
    check_permissions(text)
    check_pins(text)


def self_test(text: str) -> None:
    """Each broken variant of wheels.yml must fail the check."""
    cases = {
        "without publish job": text.replace("  publish:\n", "  publish-x:\n", 1),
        "unpinned action": text.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1", "actions/checkout@v7", 1
        ),
        "v* trigger": text.replace('tags: ["py-v*"]', 'tags: ["v*"]', 1),
        "id-token in build job": text.replace(
            "permissions:\n  contents: read", "permissions:\n  id-token: write\n  contents: read", 1
        ),
    }
    for label, mutated in cases.items():
        try:
            check(mutated)
        except SystemExit:
            continue
        fail(f"self-test: a wheels.yml {label} passed the check")
    print("pypi publish self-test: ok")


def main(argv: list[str]) -> None:
    """Check the real workflow; with --self-test also check the broken variants."""
    text = WORKFLOW.read_text(encoding="utf-8")
    check(text)
    if "--self-test" in argv:
        self_test(text)
    print("pypi publish: ok")


if __name__ == "__main__":
    main(sys.argv[1:])
