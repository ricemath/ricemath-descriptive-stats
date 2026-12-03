"""Table-driven public functions; sequences are copied into per-call C storage."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import IntEnum
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail


@dataclass(frozen=True)
class TestResult:
    """A statistic and its unitless p-value."""

    statistic: float
    p_value: float


@dataclass(frozen=True)
class Interval:
    """Lower and upper confidence bounds."""

    lower: float
    upper: float


Alternative = IntEnum("Alternative", {"TWO_SIDED": 0, "LESS": 1, "GREATER": 2})
Bias = IntEnum("Bias", {"BIASED": 0, "CORRECTED": 1})
Method = IntEnum("Method", {"EXACT": 0, "ASYMPTOTIC": 1})


def _factory(name: str, params: list) -> Callable:
    inputs = [
        (p, kind) for p, kind in params if not p.endswith("_len") and p not in ("out", "detail")
    ]
    result_type = dict(params)["out"]._type_
    annotation = (
        float
        if result_type in (ct.c_double, ct.c_float)
        else (TestResult if hasattr(result_type, "statistic") else Interval)
    )
    parameters = [
        Parameter(
            p,
            Parameter.POSITIONAL_OR_KEYWORD,
            annotation=(
                Sequence[float]
                if isinstance(k._type_, type)
                else float
                if k in (ct.c_float, ct.c_double)
                else int
            ),
        )
        for p, k in inputs
    ]
    signature = Signature(parameters, return_annotation=annotation)

    def function(*args: object, **kwargs: object) -> object:
        values = signature.bind(*args, **kwargs).arguments
        converted = {}
        for p, kind in inputs:
            value = values[p]
            if hasattr(kind, "_type_") and isinstance(kind._type_, type):
                if p == "table":
                    value = [cell for row in value for cell in row]
                    if len(value) != 4 or any(
                        not isinstance(v, int) or not 0 <= v < 2**64 for v in value
                    ):
                        message = "table must contain four uint64 counts in two rows"
                        raise ValueError(message)
                converted[p] = (kind._type_ * len(value))(*value)
            else:
                converted[p] = value
        result, detail = result_type(), ErrorDetail()
        arguments = [
            len(converted[p[:-4]]) if p.endswith("_len") else converted[p] for p, _ in params[:-2]
        ]
        check(getattr(LIB, name)(*arguments, ct.byref(result), ct.byref(detail)), detail)
        if hasattr(result, "statistic"):
            return TestResult(result.statistic, result.p_value)
        if hasattr(result, "lower"):
            return Interval(result.lower, result.upper)
        return result.value

    function.__name__ = name.removeprefix("rm_stats_")
    function.__doc__ = f"Call {name}; scratch is caller-sized workspace copied for this call."
    function.__annotations__ = {p.name: p.annotation for p in parameters} | {"return": annotation}
    function.__signature__ = signature
    return function


FUNCTIONS = {
    name.removeprefix("rm_stats_"): _factory(name, params)
    for name, (_, params) in list(PROTOTYPES.items())[:36]
}
