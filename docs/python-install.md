# Install pyrmathstats

## Install from PyPI

```sh
pip install pyrmathstats
```

The package needs Python 3.11 or newer.
The package has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One abi3 wheel works with Python 3.11 and with all later Python versions.
The list of wheels is in [python-wheels.md](python-wheels.md).

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathstats
```

On Windows (PowerShell):

```sh
py -m venv .venv
.venv\Scripts\Activate.ps1
pip install pyrmathstats
```

## Check the installation

Run this program.
It calculates the mean of four numbers.
It also shows which layer the package uses.

```python
import pyrmathstats as stats

print(stats.mean([4.0, 1.0, 3.0, 2.0]))
print(stats.__version__)
print("pyo3" if stats._native_pyo3 is not None else "ctypes")
```

The first line of the output is `2.5`.
The second line is the version of the package.
The third line is `pyo3` when you use a wheel.

## Build from source

Build from source when no wheel matches your platform.
You need a checkout of the repository, the Rust toolchain and maturin.
The file `rust-toolchain.toml` sets the Rust channel to `stable`.
The file `python/pyproject.toml` needs `maturin>=1.8,<2`.

The wheel holds the C library for the `ctypes` layer.
Build the C library first.
Copy it into `python/pyrmathstats/_lib/`.
Then build the wheel.

Run these commands from the repository root:

```sh
cargo build --release --locked -p ricemath-descriptive-stats-capi
mkdir -p python/pyrmathstats/_lib
cp target/release/libricemath_descriptive_stats_capi.so python/pyrmathstats/_lib/
cp LICENSE-MIT LICENSE-APACHE python/
(cd python && maturin build --release --offline --locked -j 2 --compatibility linux --interpreter python3 --out ../target/wheels)
pip install --no-deps --no-index --find-links target/wheels pyrmathstats
```

The `maturin` line is the build command of the repository gate, without the option `-q`.
The option `--offline` tells cargo to use only the sources in its local cache.
The build makes a file `pyrmathstats-0.1.1-cp311-abi3-<platform>.whl` in `target/wheels`.
The library file is `libricemath_descriptive_stats_capi.dylib` on macOS.
It is `ricemath_descriptive_stats_capi.dll` on Windows.
Copy the file that your platform uses.

## Use a self-built C library

The package has a second layer that uses `ctypes`.
The package uses this layer when it cannot import the compiled module.
This layer needs the C library `ricemath_descriptive_stats_capi`.

Set the environment variable `RICEMATH_STATS_LIB` to the path of your self-built C library.
Set it before you import the package.
Build the C library from the repository root with this command:

```sh
cargo build --release -p ricemath-descriptive-stats-capi
```

The library is `target/release/libricemath_descriptive_stats_capi.so` on Linux.
It is the `.dylib` file on macOS and `ricemath_descriptive_stats_capi.dll` on Windows.

If `RICEMATH_STATS_LIB` is not set, the layer looks in two places.
First it looks in the folder `_lib` next to `pyrmathstats/_native.py`.
Then it looks in `target/release/` of the repository.

## Error when no library is found

The `ctypes` layer raises `LibraryNotFoundError` when you import the package.
`LibraryNotFoundError` is a subclass of `OSError`.
The message shows the value of `RICEMATH_STATS_LIB` and the two other paths that it tried.
The original error is in `__cause__`.
The compiled module needs no C library, so a wheel does not raise this error.

## Uninstall

```sh
pip uninstall pyrmathstats
```
