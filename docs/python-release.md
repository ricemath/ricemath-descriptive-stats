# Release of the Python package pyrmathstats

The wheels workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them
to PyPI when a `py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## Release steps

1. Bump `version` in `python/pyproject.toml` (the tag must be `py-v` followed by this version).
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`. The `publish` job checks the version against the tag,
   checks that every file in `dist` starts with `pyrmathstats-`, and uploads with
   `pypa/gh-action-pypi-publish`.

## Trusted publisher (set up once on PyPI, before the first tag)

| Field | Value |
| --- | --- |
| PyPI project | `pyrmathstats` |
| Owner | `ricemath` |
| Repository | `ricemath-descriptive-stats` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |
