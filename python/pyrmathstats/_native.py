"""C ABI mirrors, ordered prototypes, and repository-local library loading."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository-local C library could not be loaded."""


class ErrorDetail(ct.Structure):
    """Caller-owned C error detail; each invocation creates its own instance."""

    _fields_ = [("code", ct.c_int32), ("set", ct.c_uint32)]
    _fields_ += [(name, ct.c_uint64) for name in ("expected", "found", "index")]
    _fields_ += [(name, ct.c_double) for name in ("expected_value", "found_value")]
    _fields_ += [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]


# Argument kinds follow the C export order; slices expand to pointer and length.
_W = "weighted_mean weighted_variance weighted_variance_frequency weighted_variance_reliability"
_XY, _D = "x:i x_len:n y:i y_len:n", "data:i data_len:n"
_EXPORTS = {
    "pearson_test": _XY + " alternative:e out:r",
    "spearman_test": _XY + " alternative:e scratch:s scratch_len:n out:r",
    "pearson": _XY + " out:o",
    "spearman": _XY + " scratch:s scratch_len:n out:o",
    "kendall_tau_b": _XY + " out:o",
    "kendall_tau_b_merge": _XY + " scratch:s scratch_len:n out:o",
    "fisher_exact": "table:t alternative:e out:r",
    "fisher_conditional_odds_ratio": "table:t out:o",
    "fisher_odds_ratio_interval": "table:t confidence:v alternative:e out:p",
    "mann_whitney": _XY + " alternative:e method:e continuity:e scratch:s scratch_len:n out:r",
    "mean": _D + " out:o",
    "variance skewness kurtosis": _D + " bias:e out:o",
    _W: _D + " weights:i weights_len:n out:o",
    "sort_values": "data:s data_len:n",
    "median": "data:s data_len:n out:o",
    "rank": _D + " method:e order:j order_len:n out_len:n out:o",
    "trimmed_mean winsorized_mean": "data:s data_len:n proportion:v out:o",
    "hodges_lehmann": _D + " scratch:s scratch_len:n out:o",
    "hodges_lehmann_shift": _XY + " scratch:s scratch_len:n out:o",
    "quantile": "data:s data_len:n p:v kind:e out:o",
    "quantile_sorted": "sorted:i sorted_len:n p:v kind:e out:o",
    "iqr": "data:s data_len:n kind:e out:o",
    "weighted_quantile": "data:s data_len:n weights:s weights_len:n p:v out:o",
    "weighted_quantile_sorted": "sorted:i sorted_len:n weights:i weights_len:n p:v out:o",
    "weighted_median": "data:s data_len:n weights:s weights_len:n out:o",
    "mad mad_normal": "data:s data_len:n scratch:s scratch_len:n out:o",
    "sn qn": _D + " scratch:s scratch_len:n out:o",
    "wilcoxon": _D + " zero:e alternative:e method:e continuity:e scratch:s scratch_len:n out:r",
}
PROTOTYPES = {}
for name, text in ((n, text) for names, text in _EXPORTS.items() for n in names.split()):
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        pointer = ct.POINTER(scalar)
        kinds: dict[str, type] = {"i": pointer, "s": pointer, "o": pointer}
        kinds |= {"n": ct.c_size_t, "e": ct.c_int32, "v": scalar}
        kinds |= {"j": ct.POINTER(ct.c_size_t), "t": ct.POINTER(ct.c_uint64)}
        for key, fields in (("r", ("statistic", "p_value")), ("p", ("lower", "upper"))):
            result = type("Result", (ct.Structure,), {"_fields_": [(n, scalar) for n in fields]})
            kinds[key] = ct.POINTER(result)
        params = [(p, kinds[k]) for p, k in (v.split(":") for v in text.split())]
        params.append(("detail", ct.POINTER(ErrorDetail)))
        PROTOTYPES["rm_stats_" + name + suffix] = ct.c_int32, params
PROTOTYPES.update(
    rm_stats_error_kind=(ct.c_int32, [("code", ct.c_int32)]),
    rm_stats_error_kind_name=(ct.c_char_p, [("code", ct.c_int32)]),
    rm_stats_version=(ct.c_char_p, []),
)


def _module_file() -> Path | None:
    """Return the file of the pyo3 module, found without an import; it keeps the C exports."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> ct.CDLL:
    """Load the environment path, _lib/, the repository build, then the pyo3 module file."""
    filename = {
        "darwin": "libricemath_descriptive_stats_capi.dylib",
        "win32": "ricemath_descriptive_stats_capi.dll",
    }.get(sys.platform, "libricemath_descriptive_stats_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_STATS_LIB")
    if configured is not None:
        path = configured
    elif bundled.is_file():
        path = str(bundled)
    elif default.is_file():
        path = str(default)
    else:
        path = str(_module_file() or default)
    try:
        library = ct.CDLL(path)
    except OSError as error:
        message = (
            f"RICEMATH_STATS_LIB={configured!r}; wheel library: {bundled}; "
            f"repository library: {default}; module file: {_module_file()}: {error}"
        )
        raise LibraryNotFoundError(message) from error
    for name, (result, params) in PROTOTYPES.items():
        function = getattr(library, name)
        function.restype, function.argtypes = result, [kind for _, kind in params]
    return library


LIB = load()
