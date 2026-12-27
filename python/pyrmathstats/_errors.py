"""Stateless translation of C statuses and caller-owned error details."""

from ._native import LIB, ErrorDetail


class StatsError(Exception):
    """A C failure with its encoded status and available detail fields."""

    status: int
    kind: int
    kind_name: str
    name: str
    reason: str
    position: int | None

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
    """An argument is outside the domain of the function."""


class NoValueError(StatsError, ArithmeticError):
    """The function has no value for these inputs."""


class NullPointerError(StatsError, ValueError):
    """A required pointer argument was null."""


class PanicError(StatsError, ArithmeticError):
    """The native code stopped with an internal failure."""


class UnknownError(StatsError, ArithmeticError):
    """The native code returned a status this package does not know."""


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the corresponding error for a nonzero C status."""
    if code:
        classes = [
            InvalidInputError,
            NoValueError,
            NullPointerError,
            PanicError,
            UnknownError,
        ]
        raise classes[(code & 255) - 1 if 1 <= code & 255 <= 5 else 4](code, detail)
