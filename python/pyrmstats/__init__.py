"""Statistics through the pyo3 module when present, else through the C ABI with ctypes.

Inputs are copied and f32 twins round to single precision. ``RICEMATH_STATS_PYO3_LIB`` names a
built pyo3 library to load as ``pyrmstats._native_pyo3`` (a repository build).
"""

import importlib.util
import os
import sys
from types import ModuleType

_types = {"TestResult", "Interval", "Alternative", "Bias", "Method"}


def _pyo3() -> ModuleType | None:
    """Return the pyo3 module, or None when it is absent or hidden from import."""
    name = __name__ + "._native_pyo3"
    path = os.environ.get("RICEMATH_STATS_PYO3_LIB")
    if path and name not in sys.modules:
        spec = importlib.util.spec_from_file_location(name, path)
        if spec is not None and spec.loader is not None:
            module = importlib.util.module_from_spec(spec)
            sys.modules[name] = module
            spec.loader.exec_module(module)
    try:
        from . import _native_pyo3
    except ImportError:
        return None
    return _native_pyo3


_native_pyo3 = _pyo3()
if _native_pyo3 is not None:
    _public = [n for n in vars(_native_pyo3) if not n.startswith("_")]
    _names = [n for n in _public if n not in _types and not n.endswith("Error")]
    globals().update({n: getattr(_native_pyo3, n) for n in _public}, __all__=_names)
    __version__ = _native_pyo3.__version__
else:
    from . import _errors, _functions, _native

    for _module in (_native, _errors, _functions):
        globals().update(
            {
                n: v
                for n, v in vars(_module).items()
                if n.endswith("Error") or n in _types
            }
        )
    globals().update(_functions.FUNCTIONS, __all__=_functions.__all__)
    __version__ = _native.LIB.rm_stats_version().decode()
