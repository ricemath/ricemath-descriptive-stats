"""Statistics through the C ABI; f32 twins round inputs to single precision."""

from ._errors import (
    InvalidInputError as InvalidInputError,
)
from ._errors import (
    NoValueError as NoValueError,
)
from ._errors import (
    NullPointerError as NullPointerError,
)
from ._errors import (
    PanicError as PanicError,
)
from ._errors import (
    StatsError as StatsError,
)
from ._errors import (
    UnknownError as UnknownError,
)
from ._functions import (
    FUNCTIONS,
)
from ._functions import (
    Alternative as Alternative,
)
from ._functions import (
    Bias as Bias,
)
from ._functions import (
    Interval as Interval,
)
from ._functions import (
    Method as Method,
)
from ._functions import (
    TestResult as TestResult,
)
from ._native import LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__all__ = list(FUNCTIONS)
globals().update(FUNCTIONS)
__version__ = LIB.rm_stats_version().decode()
