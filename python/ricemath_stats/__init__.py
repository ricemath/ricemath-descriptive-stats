"""Statistics through the C ABI; f32 twins round inputs to single precision."""

from . import _errors, _functions, _native

for _module in (_errors, _functions):
    globals().update(
        {
            n: v
            for n, v in vars(_module).items()
            if n.endswith("Error")
            or n in ("TestResult", "Interval", "Alternative", "Bias", "Method")
        }
    )
LibraryNotFoundError = _native.LibraryNotFoundError
__all__ = list(_functions.FUNCTIONS)
globals().update(_functions.FUNCTIONS)
__version__ = _native.LIB.rm_stats_version().decode()
