"""C ABI mirrors, ordered prototypes, and repository-local library loading."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository-local C library could not be loaded."""


class ErrorDetail(ct.Structure):
    """Caller-owned C error detail; each invocation creates its own instance."""

    _fields_ = (
        [("code", ct.c_int32), ("set", ct.c_uint32)]
        + [(name, ct.c_uint64) for name in ("expected", "found", "index")]
        + [(name, ct.c_double) for name in ("expected_value", "found_value")]
        + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]
    )


def _result(name: str, scalar: type, fields: tuple[str, str]) -> type:
    return type(name, (ct.Structure,), {"_fields_": [(n, scalar) for n in fields]})


TestResult = _result("TestResult", ct.c_double, ("statistic", "p_value"))
TestResultF32 = _result("TestResultF32", ct.c_float, ("statistic", "p_value"))
Interval = _result("Interval", ct.c_double, ("lower", "upper"))
IntervalF32 = _result("IntervalF32", ct.c_float, ("lower", "upper"))
# Argument kinds follow the C export order; slices expand to pointer and length.
PROTOTYPES = {
    "pearson_test": "x:i x_len:n y:i y_len:n alternative:e out:r",
    "spearman_test": "x:i x_len:n y:i y_len:n alternative:e scratch:s scratch_len:n out:r",
    "pearson": "x:i x_len:n y:i y_len:n out:o",
    "spearman": "x:i x_len:n y:i y_len:n scratch:s scratch_len:n out:o",
    "kendall_tau_b": "x:i x_len:n y:i y_len:n out:o",
    "kendall_tau_b_merge": "x:i x_len:n y:i y_len:n scratch:s scratch_len:n out:o",
    "fisher_exact": "table:t alternative:e out:r",
    "fisher_conditional_odds_ratio": "table:t out:o",
    "fisher_odds_ratio_interval": "table:t confidence:v alternative:e out:p",
    "mann_whitney": ("x:i x_len:n y:i y_len:n alternative:e method:e continuity:e "
                     "scratch:s scratch_len:n out:r"),
    "mean": "data:i data_len:n out:o",
    "variance": "data:i data_len:n bias:e out:o",
    "skewness": "data:i data_len:n bias:e out:o",
    "kurtosis": "data:i data_len:n bias:e out:o",
    "weighted_mean": "data:i data_len:n weights:i weights_len:n out:o",
    "weighted_variance": "data:i data_len:n weights:i weights_len:n out:o",
    "weighted_variance_frequency": "data:i data_len:n weights:i weights_len:n out:o",
    "weighted_variance_reliability": "data:i data_len:n weights:i weights_len:n out:o",
    "sort_values": "data:s data_len:n",
    "median": "data:s data_len:n out:o",
    "rank": "data:i data_len:n method:e order:j order_len:n out_len:n out:o",
    "trimmed_mean": "data:s data_len:n proportion:v out:o",
    "winsorized_mean": "data:s data_len:n proportion:v out:o",
    "hodges_lehmann": "data:i data_len:n scratch:s scratch_len:n out:o",
    "hodges_lehmann_shift": "x:i x_len:n y:i y_len:n scratch:s scratch_len:n out:o",
    "quantile": "data:s data_len:n p:v kind:e out:o",
    "quantile_sorted": "sorted:i sorted_len:n p:v kind:e out:o",
    "iqr": "data:s data_len:n kind:e out:o",
    "weighted_quantile": "data:s data_len:n weights:s weights_len:n p:v out:o",
    "weighted_quantile_sorted": "sorted:i sorted_len:n weights:i weights_len:n p:v out:o",
    "weighted_median": "data:s data_len:n weights:s weights_len:n out:o",
    "mad": "data:s data_len:n scratch:s scratch_len:n out:o",
    "mad_normal": "data:s data_len:n scratch:s scratch_len:n out:o",
    "sn": "data:i data_len:n scratch:s scratch_len:n out:o",
    "qn": "data:i data_len:n scratch:s scratch_len:n out:o",
    "wilcoxon": ("data:i data_len:n zero:e alternative:e method:e continuity:e "
                 "scratch:s scratch_len:n out:r"),
}


def _prototypes() -> dict:
    out = {}
    for name, text in PROTOTYPES.items():
        for suffix, scalar, result, interval in (
            ("", ct.c_double, TestResult, Interval),
            ("_f32", ct.c_float, TestResultF32, IntervalF32),
        ):
            kinds = {
                "i": ct.POINTER(scalar),
                "s": ct.POINTER(scalar),
                "n": ct.c_size_t,
                "e": ct.c_int32,
                "v": scalar,
                "j": ct.POINTER(ct.c_size_t),
                "t": ct.POINTER(ct.c_uint64),
                "o": ct.POINTER(scalar),
                "r": ct.POINTER(result),
                "p": ct.POINTER(interval),
            }
            params = [(p, kinds[k]) for p, k in (v.split(":") for v in text.split())]
            out["rm_stats_" + name + suffix] = (
                ct.c_int32,
                [*params, ("detail", ct.POINTER(ErrorDetail))],
            )
    out.update(
        rm_stats_error_kind=(ct.c_int32, [("code", ct.c_int32)]),
        rm_stats_error_kind_name=(ct.c_char_p, [("code", ct.c_int32)]),
        rm_stats_version=(ct.c_char_p, []),
    )
    return out


PROTOTYPES = _prototypes()


def load() -> ct.CDLL:
    """Load the explicit environment path or the platform's repository release library."""
    filename = {"darwin": "libricemath_stats_capi.dylib", "win32": "ricemath_stats_capi.dll"}.get(
        sys.platform, "libricemath_stats_capi.so"
    )
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_STATS_LIB")
    try:
        library = ct.CDLL(str(default) if configured is None else configured)
    except OSError as error:
        message = f"RICEMATH_STATS_LIB={configured!r}; repository library: {default}: {error}"
        raise LibraryNotFoundError(message) from error
    for name, (result, params) in PROTOTYPES.items():
        function = getattr(library, name)
        function.restype, function.argtypes = result, [kind for _, kind in params]
    return library


LIB = load()
