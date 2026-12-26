"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md.

Standard library only. The code cells run one after the other in one namespace; the
printed text and the value of the last expression of each cell are stored as outputs.
Lines that start with % are left out of the run (the install line).

Usage: python3 tools/gen_notebook.py [--check] [--out PATH]
Run it with the package on the path (PYTHONPATH=python and RICEMATH_STATS_LIB set).
"""

import argparse
import ast
import code
import contextlib
import hashlib
import io
import json
import sys
from pathlib import Path
from typing import Any, NoReturn

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
KERNEL = {
    "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
    "language_info": {"name": "python"},
}


def fail(message: str) -> NoReturn:
    """Stop the generator with a message."""
    raise ValueError(message)


def parse(text: str) -> list[tuple[str, str]]:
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
            fail(f"only ```python blocks are allowed: {line!r}")
        else:
            prose.append(line)
    if code is not None:
        fail("unclosed ```python block")
    flush(cells, prose)
    return cells


def flush(cells: list[tuple[str, str]], prose: list[str]) -> None:
    """Add the prose lines as one markdown cell when they hold text."""
    body = "\n".join(prose).strip("\n")
    if body.strip():
        cells.append(("md", body))


def execute(
    sources: list[tuple[int, str]],
) -> tuple[dict[int, tuple[str, str | None]], dict[str, Any]]:
    """Run the code sources in one namespace, with matplotlib hidden.

    The stored text must not depend on the computer: matplotlib counts as absent here,
    so the cells always print "not available". Return the outputs as
    {index: (printed text, repr of the last value or None)} and the namespace.
    """
    # A None entry in sys.modules makes `import matplotlib` raise ImportError.
    modules: dict[str, Any] = sys.modules
    had = "matplotlib" in modules
    saved = modules.get("matplotlib")
    modules["matplotlib"] = None
    try:
        return run_cells(sources)
    finally:
        if had:
            modules["matplotlib"] = saved
        else:
            modules.pop("matplotlib", None)


def run_cells(
    sources: list[tuple[int, str]],
) -> tuple[dict[int, tuple[str, str | None]], dict[str, Any]]:
    """Run the code sources in one namespace (see execute)."""
    namespace: dict[str, Any] = {"__name__": "__notebook__"}
    outputs: dict[int, tuple[str, str | None]] = {}
    interpreter = code.InteractiveInterpreter(locals=namespace)
    for index, source in sources:
        kept = "\n".join(line for line in source.split("\n") if not line.startswith("%"))
        tree = ast.parse(kept)
        name = f"<cell {index}>"
        body = tree.body.copy()
        last = body.pop() if body and isinstance(body[-1], ast.Expr) else None
        values: list[Any] = []
        buffer = io.StringIO()
        previous = sys.displayhook
        sys.displayhook = values.append
        try:
            with contextlib.redirect_stdout(buffer):
                if body:
                    module = ast.Module(body=body, type_ignores=[])
                    interpreter.runcode(compile(module, name, "exec"))
                if last is not None:
                    interpreter.runcode(compile(ast.Interactive(body=[last]), name, "single"))
        finally:
            sys.displayhook = previous
        value = values[-1] if values else None
        outputs[index] = (buffer.getvalue(), None if value is None else repr(value))
    return outputs, namespace


def split_lines(text: str) -> list[str]:
    """Return the nbformat source list: every line ends with a newline except the last."""
    lines = text.split("\n")
    return [line + "\n" for line in lines[:-1]] + ([lines[-1]] if lines[-1] else [])


def build(cells: list[tuple[str, str]]) -> dict[str, Any]:
    """Return the notebook as a dict with deterministic cell ids and outputs."""
    code_sources = [(i, text) for i, (kind, text) in enumerate(cells) if kind == "code"]
    outputs, _ = execute(code_sources)
    notebook_cells = []
    count = 0
    for i, (kind, text) in enumerate(cells):
        cell_id = hashlib.sha256(f"{i}\n{kind}\n{text}".encode()).hexdigest()[:16]
        cell: dict[str, Any] = {
            "cell_type": kind,
            "id": cell_id,
            "metadata": {},
            "source": split_lines(text),
        }
        if kind == "code":
            count += 1
            printed, result = outputs[i]
            stored = []
            if printed:
                stdout = {"name": "stdout", "output_type": "stream", "text": split_lines(printed)}
                stored.append(stdout)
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


def render(text: str) -> bytes:
    """Return the notebook bytes for the markdown source text."""
    notebook = build(parse(text))
    return (json.dumps(notebook, indent=1, sort_keys=True, ensure_ascii=True) + "\n").encode()


def main(argv: list[str]) -> int:
    """Write or check the notebook; return the exit status."""
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--check", action="store_true", help="fail when the notebook is stale")
    parser.add_argument("--out", type=Path, default=TARGET, help="where to write the notebook")
    args = parser.parse_args(argv)
    data = render(SOURCE.read_text(encoding="utf-8"))
    if args.check:
        current = args.out.read_bytes() if args.out.exists() else b""
        if current != data:
            shown = TARGET.relative_to(ROOT)
            print(f"{shown} is stale: run python3 tools/gen_notebook.py", file=sys.stderr)
            return 1
        print(f"notebook up to date: {len(data)} bytes")
        return 0
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(data)
    print(f"wrote {args.out} ({len(data)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
