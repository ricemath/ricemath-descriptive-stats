# Worker notes STATS-PYTHON-PYO3-PYRMSTATS-3
Plan: read AGENTS.md/PLAN.md, inspect python/ (pyo3 crate, pyproject, tests), tools/gate.sh wheel step.
Then: switch pyproject to maturin pyo3 abi3, gate wheel step builds+installs into fresh venv and replays,
wheels.yml to maturin-action with owner pins, docs/python.md note, tests proving each criterion.
- turn 14: pyproject->maturin, gate step, tests, wheels.yml written; next docs + run gate
- turn 18: docs written (overhead numbers pending measurement); full gate running in background
