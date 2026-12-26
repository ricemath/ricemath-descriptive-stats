#!/usr/bin/env python3
"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md.

Standard library only. The code cells run one after the other in one namespace; the
printed text and the value of the last expression of each cell are stored as outputs.
Lines that start with % are left out of the run (the install line).

Usage: python3 tools/gen_notebook.py [--check] [--out PATH]
Run it with the package on the path (PYTHONPATH=python and RICEMATH_STATS_LIB set).
"""

import argparse
import ast
import contextlib
import hashlib
import io
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
KERNEL = {
    "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
    "language_info": {"name": "python"},
}


def parse(text):
    """Split the text into (kind, text) pairs; kind is 'md' or 'code'."""
    cells = []
    prose = []
    code = None
    for line in text.splitlines():
        if code is not None:
            if line == "```":
                cells.append(("code", "\n".join(code)))
                code = None
            else:
                code.append(line)
        elif line == "```python":
            flush(cells, prose)
            prose = []
            code = []
        elif line.startswith("```"):
            raise ValueError(f"only ```python blocks are allowed: {line!r}")
        else:
            prose.append(line)
    if code is not None:
        raise ValueError("unclosed ```python block")
    flush(cells, prose)
    return cells


def flush(cells, prose):
    """Add the prose lines as one markdown cell when they hold text."""
    body = "\n".join(prose).strip("\n")
    if body.strip():
        cells.append(("md", body))


def execute(sources):
    """Run the code sources in one namespace.

    Return the outputs as {index: (printed text, repr of the last value or None)} and the namespace.
    """
    namespace = {"__name__": "__notebook__"}
    outputs = {}
    for index, source in sources:
        kept = "\n".join(line for line in source.split("\n") if not line.startswith("%"))
        tree = ast.parse(kept)
        last = None
        if tree.body and isinstance(tree.body[-1], ast.Expr):
            last = ast.Expression(tree.body.pop().value)
        buffer = io.StringIO()
        value = None
        with contextlib.redirect_stdout(buffer):
            exec(compile(tree, f"<cell {index}>", "exec"), namespace)
            if last is not None:
                value = eval(compile(last, f"<cell {index}>", "eval"), namespace)
        outputs[index] = (buffer.getvalue(), None if value is None else repr(value))
    return outputs, namespace


def split_lines(text):
    """Return the nbformat source list: every line ends with a newline except the last."""
    lines = text.split("\n")
    return [line + "\n" for line in lines[:-1]] + ([lines[-1]] if lines[-1] else [])


def build(cells):
    """Return the notebook as a dict with deterministic cell ids and outputs."""
    code_sources = [(i, text) for i, (kind, text) in enumerate(cells) if kind == "code"]
    outputs, _ = execute(code_sources)
    notebook_cells = []
    count = 0
    for i, (kind, text) in enumerate(cells):
        cell_id = hashlib.sha256(f"{i}\n{kind}\n{text}".encode("utf-8")).hexdigest()[:16]
        cell = {"cell_type": kind, "id": cell_id, "metadata": {}, "source": split_lines(text)}
        if kind == "code":
            count += 1
            printed, result = outputs[i]
            stored = []
            if printed:
                stored.append({"name": "stdout", "output_type": "stream", "text": split_lines(printed)})
            if result is not None:
                stored.append(
                    {
                        "data": {"text/plain": split_lines(result)},
                        "execution_count": count,
                        "metadata": {},
                        "output_type": "execute_result",
                    }
                )
            cell["execution_count"] = count
            cell["outputs"] = stored
        notebook_cells.append(cell)
    return {"cells": notebook_cells, "metadata": KERNEL, "nbformat": 4, "nbformat_minor": 5}


def render(text):
    """Return the notebook bytes for the markdown source text."""
    notebook = build(parse(text))
    return (json.dumps(notebook, indent=1, sort_keys=True, ensure_ascii=True) + "\n").encode("utf-8")


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--check", action="store_true", help="fail when the notebook is stale")
    parser.add_argument("--out", type=Path, default=TARGET, help="where to write the notebook")
    args = parser.parse_args(argv)
    data = render(SOURCE.read_text(encoding="utf-8"))
    if args.check:
        current = args.out.read_bytes() if args.out.exists() else b""
        if current != data:
            print(f"{TARGET.relative_to(ROOT)} is stale: run python3 tools/gen_notebook.py", file=sys.stderr)
            return 1
        print(f"notebook up to date: {len(data)} bytes")
        return 0
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(data)
    print(f"wrote {args.out} ({len(data)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
