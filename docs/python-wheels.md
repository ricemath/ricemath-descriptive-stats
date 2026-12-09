# pyrmathstats wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
It uses maturin with the `abi3` setting for Python 3.11 and newer.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux | x86_64 | `ubuntu-24.04` | `linux` |
| Linux | aarch64 | `ubuntu-24.04-arm` | `linux` |
| macOS | x86_64 | `macos-15-intel` | `macosx` |
| macOS | aarch64 | `macos-15` | `macosx` |
| Windows | x64 | `windows-2022` | `win_amd64` |

Each wheel has the Python tag `cp311-abi3`.
The workflow builds no `musllinux` wheel and no `py3-none` wheel.
The workflow passes `--compatibility linux` to maturin on Linux.
A local build on a Linux x86_64 machine made the file `pyrmathstats-0.1.1-cp311-abi3-linux_x86_64.whl`.
The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0` for macOS.
The workflow and `python/pyproject.toml` set no minimum glibc version.

## What is inside a wheel

A wheel holds these files in the folder `pyrmathstats`:

- the compiled pyo3 module `_native_pyo3.abi3.so` (a `.pyd` file on Windows)
- the package files `__init__.py` and `__init__.pyi`
- the `ctypes` layer: `_native.py`, `_errors.py` and `_functions.py`
- the C library `_lib/libricemath_descriptive_stats_capi.so` (`.dylib` on macOS, `.dll` on Windows)
- the marker file `py.typed`

The `.dist-info` folder of the wheel holds the two licence files and a software bill of materials file.
The `ctypes` layer is the fallback.
The package uses it only when it cannot import the compiled module.

## Dependencies

The package has no runtime dependency.
The list `dependencies` in `python/pyproject.toml` is empty.
The build needs `maturin>=1.8,<2`.

## Source distribution

The workflow builds no source distribution.
It uploads only the wheels.
To build from source, read [python-install.md](python-install.md).

## How a release is made

A release starts when you push a tag `py-v<version>`.
The tag must match `version` in `python/pyproject.toml`.
The workflow builds the wheels, then the `publish` job uploads them to PyPI.
The job uses PyPI trusted publishing, so the workflow needs no token.
The steps are in [python-release.md](python-release.md).
