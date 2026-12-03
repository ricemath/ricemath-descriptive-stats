"""Stateless translation of C statuses and caller-owned error details."""

from ._native import LIB, ErrorDetail


class StatsError(Exception):
    """A C failure with its encoded status and available detail fields."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy all present detail fields before the native call's storage expires."""
        self.status, self.kind = status, LIB.rm_stats_error_kind(status)
        self.kind_name = LIB.rm_stats_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= 256 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(StatsError, ValueError):
    """An invalid core input."""


class NoValueError(StatsError, ArithmeticError):
    """Valid inputs with no numeric value."""


class NullPointerError(StatsError, ValueError):
    """A required C pointer was null."""


class PanicError(StatsError, ArithmeticError):
    """The C boundary caught an internal panic."""


class UnknownError(StatsError, ArithmeticError):
    """An unrecognized core failure."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the corresponding error for a nonzero C status."""
    if code:
        classes = (
            StatsError,
            InvalidInputError,
            NoValueError,
            NullPointerError,
            PanicError,
            UnknownError,
        )
        kind = LIB.rm_stats_error_kind(code)
        raise classes[kind if 0 <= kind < len(classes) else 5](code, detail)
