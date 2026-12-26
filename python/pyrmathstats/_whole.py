"""Describe a sample, compare two groups and compare pairs, each in one call, over the C ABI.

Each function has an f64 form and an `_f32` twin. An absent value is `None`. The record of a
measured input has the standard error and the intervals; there is no other form.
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


def _dataclass(
    name: str,
    text: str,
    counts: Sequence[str],
    floats: Sequence[str],
    optional: Sequence[str] = (),
) -> type:
    """Return the frozen record `name` with the docstring `text`; `optional` fields may be None."""
    fields: list[Any] = [(c, int) for c in counts]
    fields += [(f, float | None if f in optional else float) for f in floats]
    return make_dataclass(name, fields, frozen=True, namespace={"__doc__": text})


_SUMMARY_DOC = (
    "One sample in one record. The unit of the data applies to every field except `count`,\n"
    "    `skewness` and `kurtosis`.\n\n"
    "    `variance` is in the square of the unit. `mean_low` and `mean_high` are the t interval\n"
    "    of the mean at the given confidence. `skewness` and `kurtosis` are `None` when the\n"
    "    sample is too small or has no spread.\n\n"
    "    Example: `describe_sample(data=[2, 4, 4, 4, 5, 5, 7, 9], confidence=0.95).mean` is 5.0\n"
    "    (unit of the data).\n    "
)
_GROUPS_DOC = (
    "Two independent groups in one record (Welch t test). Differences are x minus y, in the\n"
    "    unit of the data.\n\n"
    "    `cohen_d`, `hedges_g`, `g_low` and `g_high` have no unit.\n\n"
    "    Example: `compare_two_groups(x=[5.1, 4.9, 5.6, 5.8, 6.0],\n"
    "    y=[4.2, 4.4, 4.8, 4.1, 4.6, 4.5], confidence=0.95).difference` is about 1.0467\n"
    "    (unit of the data).\n    "
)
_PAIRED_DOC = (
    "Paired values in one record. Differences are after minus before, in the unit of the data.\n\n"
    "    `effect_dz`, `dz_low` and `dz_high` have no unit.\n\n"
    "    Example: `compare_paired(before=[120, 132, 128, 141, 135],\n"
    "    after=[115, 128, 127, 133, 130], confidence=0.95).mean_difference` is -4.6\n"
    "    (unit of the data).\n    "
)

SampleSummary = _dataclass(
    "SampleSummary",
    _SUMMARY_DOC,
    ["count"],
    [*_SUMMARY, "kurtosis"],
    ("skewness", "kurtosis"),
)
GroupComparison = _dataclass("GroupComparison", _GROUPS_DOC, ["count_x", "count_y"], _GROUPS)
PairedComparison = _dataclass("PairedComparison", _PAIRED_DOC, ["count"], _PAIRED)


def _record(name: str, scalar: type, head: list[str], tail: list[str], *, flags: bool) -> type:
    """Return the C record `name` of the float type; a flagged field is followed by its flag."""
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


def _describe(name: str, scalar: type) -> Callable[..., object]:
    """Return `describe_sample` over `scalar` under the C name `name`."""
    record = _record("SummaryC", scalar, ["count"], [*_SUMMARY, "kurtosis"], flags=True)

    def public(data: Sequence[float], confidence: float) -> object:
        """Describe one sample; see `SampleSummary`."""
        out, work = record(), _array(scalar, [0.0] * len(data))
        pointer = ct.POINTER(scalar)
        kinds = [pointer, _N, scalar, pointer, _N, ct.c_void_p]
        args = [_array(scalar, data), len(data), confidence, work, len(data), ct.byref(out)]
        _call(name, kinds, args)
        return SampleSummary(out.count, **_numbers(out, [*_SUMMARY, "kurtosis"]))

    return public


def _two(
    name: str,
    scalar: type,
    record: type,
    shape: tuple[type, Sequence[str], Sequence[str]],
    names: tuple[str, str],
) -> Callable[..., object]:
    """Return a function of two lists and a confidence; `shape` is (result, fields, counts)."""
    result, fields, counts = shape
    pointer = ct.POINTER(scalar)

    def public(*, confidence: float, **lists: Sequence[float]) -> object:
        """Compare two lists; see the record."""
        if sorted(lists) != sorted(names):
            msg = f"expected keyword arguments {names[0]}, {names[1]} and confidence"
            raise TypeError(msg)
        first, second = lists[names[0]], lists[names[1]]
        out = record()
        kinds = [pointer, _N, pointer, _N, scalar, ct.c_void_p]
        args = [
            _array(scalar, first),
            len(first),
            _array(scalar, second),
            len(second),
            confidence,
            ct.byref(out),
        ]
        _call(name, kinds, args)
        return result(*(getattr(out, c) for c in counts), **_numbers(out, fields))

    return public


def _make(base: str, suffix: str, scalar: type) -> Callable[..., object]:
    """Return the public function `base` with `suffix` ("" or "_f32") over `scalar`."""
    name = f"rm_stats_{base}{suffix}"
    function: Callable[..., object]
    if base == "describe_sample":
        function = _describe(name, scalar)
    elif base == "compare_two_groups":
        counts = ["count_x", "count_y"]
        record = _record("GroupsC", scalar, counts, list(_GROUPS), flags=False)
        function = _two(name, scalar, record, (GroupComparison, _GROUPS, counts), ("x", "y"))
    else:
        record = _record("PairedC", scalar, ["count"], list(_PAIRED), flags=False)
        function = _two(
            name, scalar, record, (PairedComparison, _PAIRED, ["count"]), ("before", "after")
        )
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
