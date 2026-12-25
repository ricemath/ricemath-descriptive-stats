"""Build the pyrmathstats platform wheel with the C library of capi/ inside pyrmathstats/_lib/."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BUILD = ROOT / "target" / "python-build"
LIBRARIES = {
    "darwin": "libricemath_descriptive_stats_capi.dylib",
    "win32": "ricemath_descriptive_stats_capi.dll",
}


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    return LIBRARIES.get(sys.platform, "libricemath_descriptive_stats_capi.so")


class BuildWithLibrary(build_py):
    """Build the Rust C library with cargo and copy it into the build copy of _lib/."""

    def run(self) -> None:
        """Run cargo in the repository root, then copy the library next to _native.py."""
        super().run()
        # The manifest path selects the repository root, so cargo writes to ROOT/target/.
        manifest = str(ROOT / "Cargo.toml")
        command = [
            "cargo",
            "build",
            "--release",
            "--locked",
            "-p",
            "ricemath-descriptive-stats-capi",
        ]
        self.spawn([*command, "--manifest-path", manifest])
        target = os.environ.get("CARGO_BUILD_TARGET")
        release = (
            ROOT / "target" / target / "release"
            if target
            else ROOT / "target" / "release"
        )
        destination = Path(self.build_lib) / "pyrmathstats" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), destination / library_name())


class PlatformDistribution(Distribution):
    """A distribution with a native part, so the wheel is never tagged -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the C library in _lib/."""
        return True


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no Python ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


BUILD.mkdir(parents=True, exist_ok=True)
# Copy the root licence files that pyproject.toml names; python/.gitignore ignores the copies.
for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
    if (ROOT / licence).is_file():
        shutil.copyfile(ROOT / licence, HERE / licence)
setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
