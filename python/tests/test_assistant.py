"""The assistant description file is in the package and equals docs/assistant/functions.json."""

import json
from importlib.resources import files
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


def test_assistant_json_is_in_the_package_and_equals_the_docs_copy() -> None:
    """Open the file with importlib.resources and compare it with the docs copy."""
    packaged = files("pyrmathstats").joinpath("assistant.json").read_bytes()
    assert packaged == (ROOT / "docs/assistant/functions.json").read_bytes()
    assert json.loads(packaged)["library"] == "pyrmathstats"
