"""Statistics through the pyo3 module when present, else through the C ABI with ctypes.

Inputs are copied and f32 twins round to single precision.
"""

import importlib
from types import ModuleType

_types = {"TestResult", "Interval", "Alternative", "Bias", "Method", "RatioResult"}


def _pyo3() -> ModuleType | None:
    """Return the pyo3 module, or None when it is absent or hidden from import."""
    try:
        return importlib.import_module(__name__ + "._native_pyo3")
    except ImportError:
        return None


_native_pyo3 = _pyo3()
if _native_pyo3 is not None:
    _public = [n for n in vars(_native_pyo3) if not n.startswith("_")]
    _names = [n for n in _public if n not in _types and not n.endswith("Error")]
    globals().update({n: getattr(_native_pyo3, n) for n in _public}, __all__=_names)
    __version__ = _native_pyo3.__version__
    try:
        from . import _analysis as _extra
    except OSError:  # the C library is absent: only the native functions exist
        pass
    else:
        from . import _counts

        _missing = {n: f for n, f in _extra.ANALYSIS.items() if n not in globals()}
        _missing |= {n: f for n, f in _counts.COUNTS.items() if n not in globals()}
        globals().update(_missing, **_extra.RECORDS, **_counts.RECORDS)
        globals().update(__all__=[*_names, *_missing])
else:
    from . import _errors, _functions, _native

    for _module in (_native, _errors, _functions):
        globals().update(
            {n: v for n, v in vars(_module).items() if n.endswith("Error") or n in _types}
        )
    from . import _analysis as _extra
    from . import _counts

    globals().update(
        _functions.FUNCTIONS,
        **_extra.ANALYSIS,
        **_counts.COUNTS,
        **_extra.RECORDS,
        **_counts.RECORDS,
        __all__=[*_functions.__all__, *_extra.ANALYSIS, *_counts.COUNTS],
    )
    __version__ = _native.LIB.rm_stats_version().decode()

try:
    from . import _hypothesis as _tests
except OSError:  # the C library is absent: the t, ANOVA and variance tests are not offered
    pass
else:
    globals().update(
        _tests.HYPOTHESIS, **_tests.RECORDS, __all__=[*globals()["__all__"], *_tests.HYPOTHESIS]
    )

_STREAMING = (
    "ExponentialMoments",
    "QuantileSketch",
    "RunningCovariance",
    "RunningHistogram",
    "RunningMoments",
    "RunningWeighted",
)
try:
    from ._streaming import (
        ExponentialMoments as ExponentialMoments,
    )
    from ._streaming import (
        QuantileSketch as QuantileSketch,
    )
    from ._streaming import (
        RunningCovariance as RunningCovariance,
    )
    from ._streaming import (
        RunningHistogram as RunningHistogram,
    )
    from ._streaming import (
        RunningMoments as RunningMoments,
    )
    from ._streaming import (
        RunningWeighted as RunningWeighted,
    )
except OSError:  # the C library is absent
    pass
else:
    globals()["__all__"] = [*globals().get("__all__", []), *_STREAMING]

try:
    from . import _number_forms
except OSError:  # the C library is absent: the ratio and integer forms are not offered
    pass
else:
    _number_forms.install(globals())
