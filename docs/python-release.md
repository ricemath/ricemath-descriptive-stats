# Release of the Python package pyrmathstats

The wheels workflow `.github/workflows/wheels.yml` builds the platform wheels and publishes them
to PyPI when a `py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## Version

The version of the Python package follows the version of the crate `ricemath-descriptive-stats`.
The first PyPI release is 0.1.1 and its tag is `py-v0.1.1`.
The gate fails when `python/pyproject.toml` and the root `Cargo.toml` state different versions.

## Release steps

1. Set `version` in `python/pyproject.toml` to the version of the root `Cargo.toml`
   (the tag must be `py-v` followed by this version).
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
