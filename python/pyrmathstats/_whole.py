"""Describe a sample, compare two groups and compare pairs, each in one call, over the C ABI.

Each function has an f64 form and an `_f32` twin. An absent value is `None`. The record of a measured
input has the standard error and the intervals; there is no other form.
"""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from typing import Any

from ._analysis import _array, _call

_N = ct.c_size_t


_SUMMARY = ("mean", "variance", "std_dev", "std_error", "mean_low", "mean_high", "smallest")
_SUMMARY += ("q1", "median", "q3", "largest", "iqr", "skewness")
_GROUPS = ("mean_x", "mean_y", "difference", "t", "df", "p_two_sided", "difference_low")
_GROUPS += ("difference_high", "cohen_d", "hedges_g", "g_low", "g_high")
_PAIRED = ("mean_difference", "sd_difference", "t", "df", "p_two_sided", "difference_low")
_PAIRED += ("difference_high", "effect_dz", "dz_low", "dz_high")


def _dataclass(name: str, text: str, counts: list[str], floats: Sequence[str], optional: Sequence[str] = ()) -> type:
    """Return the frozen record `name` with the docstring `text`; a field in `optional` may be None."""
    fields: list[Any] = [(c, int) for c in counts]
    fields += [(f, float | None if f in optional else float) for f in floats]
    cls = make_dataclass(name, fields, frozen=True)
    cls.__doc__ = text
    return cls


SampleSummary = _dataclass(
    "SampleSummary", 'One sample in one record. The unit of the data applies to every field except `count`, `skewness` and `kurtosis`.\n\n    `variance` is in the square of the unit. `mean_low` and `mean_high` are the t interval of the mean at\n    the given confidence. `skewness` and `kurtosis` are `None` when the sample is too small or has no spread.\n\n    Example: `describe_sample(data=[2, 4, 4, 4, 5, 5, 7, 9], confidence=0.95).mean` is 5.0 (unit of the data).\n    ', ["count"], [*_SUMMARY, "kurtosis"], ("skewness", "kurtosis")
)
GroupComparison = _dataclass("GroupComparison", 'Two independent groups in one record (Welch t test). Differences are x minus y, in the unit of the data.\n\n    `cohen_d`, `hedges_g`, `g_low` and `g_high` have no unit.\n\n    Example: `compare_two_groups(x=[5.1, 4.9, 5.6, 5.8, 6.0], y=[4.2, 4.4, 4.8, 4.1, 4.6, 4.5], confidence=0.95).difference`\n    is about 1.0467 (unit of the data).\n    ', ["count_x", "count_y"], _GROUPS)
PairedComparison = _dataclass("PairedComparison", 'Paired values in one record. Differences are after minus before, in the unit of the data.\n\n    `effect_dz`, `dz_low` and `dz_high` have no unit.\n\n    Example: `compare_paired(before=[120, 132, 128, 141, 135], after=[115, 128, 127, 133, 130], confidence=0.95).mean_difference`\n    is -4.6 (unit of the data).\n    ', ["count"], _PAIRED)


def _record(name: str, scalar: type, head: list[str], tail: list[str], flags: bool) -> type:
    """Return the C record `name` of the float type; a flagged field is followed by its `has_` flag."""
    fields: list[Any] = [(f, ct.c_uint64) for f in head]
    for f in tail:
        fields.append((f, scalar))
        if flags and f in ("skewness", "kurtosis"):
            fields.append((f"has_{f}", ct.c_int32))
    return type(name, (ct.Structure,), {"_fields_": fields})


def _numbers(out: ct.Structure, names: Sequence[str]) -> dict[str, float | None]:
    """Return the fields of the C record; a field with a `has_` flag of 0 is None."""
    value: dict[str, float | None] = {}
    for f in names:
        flag = getattr(out, f"has_{f}", 1)
        value[f] = getattr(out, f) if flag else None
    return value


def _describe(name: str, scalar: type) -> Callable[..., Any]:
    """Return `describe_sample` over `scalar` under the C name `name`."""
    record = _record("SummaryC", scalar, ["count"], [*_SUMMARY, "kurtosis"], flags=True)

    def public(data: Sequence[float], confidence: float) -> Any:
        """Describe one sample; see `SampleSummary`."""
        out, work = record(), _array(scalar, [0.0] * len(data))
        pointer = ct.POINTER(scalar)
        kinds = [pointer, _N, scalar, pointer, _N, ct.c_void_p]
        _call(name, kinds, [_array(scalar, data), len(data), confidence, work, len(data), ct.byref(out)])
        return SampleSummary(out.count, **_numbers(out, [*_SUMMARY, "kurtosis"]))

    return public


def _two(name: str, scalar: type, record: type, result: type, fields: Sequence[str], counts: Sequence[str]) -> Callable[..., Any]:
    """Return a function of two lists and a confidence that gives `result`."""
    pointer = ct.POINTER(scalar)

    def public(first: Sequence[float], second: Sequence[float], confidence: float) -> Any:
        """Compare two lists; see the record."""
        out = record()
        kinds = [pointer, _N, pointer, _N, scalar, ct.c_void_p]
        args = [_array(scalar, first), len(first), _array(scalar, second), len(second), confidence, ct.byref(out)]
        _call(name, kinds, args)
        return result(*(getattr(out, c) for c in counts), **_numbers(out, fields))

    return public


def _make(base: str, suffix: str, scalar: type) -> Callable[..., Any]:
    """Return the public function `base` with `suffix` ("" or "_f32") over `scalar`."""
    name = f"rm_stats_{base}{suffix}"
    function: Callable[..., Any]
    if base == "describe_sample":
        function = _describe(name, scalar)
    elif base == "compare_two_groups":
        record = _record("GroupsC", scalar, ["count_x", "count_y"], list(_GROUPS), flags=False)
        function = _two(name, scalar, record, GroupComparison, _GROUPS, ["count_x", "count_y"])
    else:
        record = _record("PairedC", scalar, ["count"], list(_PAIRED), flags=False)
        function = _two(name, scalar, record, PairedComparison, _PAIRED, ["count"])
    function.__name__ = base + suffix
    return function


NAMES = ["describe_sample", "compare_two_groups", "compare_paired"]
RECORDS = {
    "SampleSummary": SampleSummary,
    "GroupComparison": GroupComparison,
    "PairedComparison": PairedComparison,
}
WHOLE = {
    base + suffix: _make(base, suffix, scalar)
    for base in NAMES
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}
