"""Statistics through the C ABI; f32 twins round inputs to single precision."""

from enum import IntEnum

from . import _errors, _functions, _native

Alternative = IntEnum("Alternative", {"TWO_SIDED": 0, "LESS": 1, "GREATER": 2})
Bias = IntEnum("Bias", {"BIASED": 0, "CORRECTED": 1})
Method = IntEnum("Method", {"EXACT": 0, "ASYMPTOTIC": 1})
_types = {"TestResult", "Interval"}
for _module in (_errors, _functions):
    globals().update({n: v for n, v in vars(_module).items() if n.endswith("Error") or n in _types})
LibraryNotFoundError = _native.LibraryNotFoundError
globals().update(_functions.FUNCTIONS, __all__=list(_functions.FUNCTIONS))
__version__ = _native.LIB.rm_stats_version().decode()
