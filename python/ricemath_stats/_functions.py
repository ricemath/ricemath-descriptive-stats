"""Table-driven public functions; sequences are copied into per-call C storage."""

import ctypes as ct
from collections.abc import Callable, Sequence
from dataclasses import make_dataclass
from enum import IntEnum
from inspect import Parameter, Signature
from itertools import chain

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail

TestResult = make_dataclass("TestResult", [("statistic", float), ("p_value", float)], frozen=True)
Interval = make_dataclass("Interval", [("lower", float), ("upper", float)], frozen=True)
Alternative = IntEnum("Alternative", {"TWO_SIDED": 0, "LESS": 1, "GREATER": 2})
Bias = IntEnum("Bias", {"BIASED": 0, "CORRECTED": 1})
Method = IntEnum("Method", {"EXACT": 0, "ASYMPTOTIC": 1})


def _factory(name: str, params: list) -> Callable:
    inputs = [(p, k) for p, k in params if not p.endswith("_len") and p not in ("out", "detail")]
    scalars = {ct.POINTER(t): t for t in (ct.c_float, ct.c_double, ct.c_uint64, ct.c_size_t)}
    result_type = dict(params)["out"]._type_
    result_fields = {"statistic": TestResult, "lower": Interval}
    annotation = next((v for k, v in result_fields.items() if hasattr(result_type, k)), float)
    kinds = {ct.c_float: float, ct.c_double: float, ct.c_int32: int}
    kinds[ct.POINTER(ct.c_uint64)] = Sequence[Sequence[int]]
    parameters = [
        Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=kinds.get(k, Sequence[float]))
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
                    value = list(chain.from_iterable(value))
                    if len(value) != 4 or any(
                        not isinstance(v, int) or not 0 <= v < 2**64 for v in value
                    ):
                        message = "table must contain four uint64 counts in two rows"
                        raise ValueError(message)
                scalar = scalars[kind]
                converted[p] = (scalar * len(value))(*value)
            else:
                converted[p] = value
        result, detail = result_type(), ErrorDetail()
        arguments = [
            len(converted[p[:-4]]) if p.endswith("_len") else converted[p] for p, _ in params[:-2]
        ]
        check(getattr(LIB, name)(*arguments, ct.byref(result), ct.byref(detail)), detail)
        if annotation is float:
            return result.value
        return annotation(*(getattr(result, field) for field, _ in result._fields_))

    function.__name__ = name.removeprefix("rm_stats_")
    function.__doc__ = f"Call {name}; scratch is caller-sized workspace copied for this call."
    function.__annotations__ = {p.name: p.annotation for p in parameters} | {"return": annotation}
    function.__signature__ = signature
    return function


FUNCTIONS = {
    name.removeprefix("rm_stats_"): _factory(name, params)
    for name, (_, params) in list(PROTOTYPES.items())[:36]
}
__all__: list[str]
globals().update(__all__=list(FUNCTIONS))
