"""Statistics through the C ABI; f32 twins round inputs to single precision."""

from . import _errors, _functions, _native

for _module in (_errors, _functions, _native):
    globals().update({n: v for n, v in vars(_module).items() if not n.startswith("_")})
__all__ = list(_functions.FUNCTIONS)
globals().update(_functions.FUNCTIONS)
__version__ = _native.LIB.rm_stats_version().decode()
