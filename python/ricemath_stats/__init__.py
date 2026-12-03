"""Statistics through the C ABI; inputs are copied and f32 twins round to single precision."""

from . import _errors, _functions, _native

_types = {"TestResult", "Interval", "Alternative", "Bias", "Method"}
for _module in (_native, _errors, _functions):
    globals().update({n: v for n, v in vars(_module).items() if n.endswith("Error") or n in _types})
globals().update(_functions.FUNCTIONS, __all__=_functions.__all__)
__version__ = _native.LIB.rm_stats_version().decode()
