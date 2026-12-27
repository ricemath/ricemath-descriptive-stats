"""Names that vulture cannot see used: public API read by other modules or by .pyi stubs.

Each name below is part of the public surface of pyrmathstats (kept by the type-completeness
task), so vulture must not report it. Run: vulture python/pyrmathstats tools/vulture_whitelist.py

Each name is read as an attribute of ``_``, the vulture whitelist form. The names are not
defined here: the attribute reads only mark them as used.
"""

from typing import Any


class _Sink:
    """Accepts any attribute read; the reads exist only for vulture."""

    def __getattr__(self, name: str) -> Any:
        return None


_ = _Sink()

# _errors.py: fields set on the exception and read by user code.
_position = (_.position,)  # set in StatsError.__init__, read by callers
# _functions.py: result fields and enum members exported through __init__.pyi.
_result_fields = (_.statistic, _.p_value, _.lower, _.upper)  # TestResult and Interval fields
_alternative = (_.TWO_SIDED, _.LESS, _.GREATER)  # Alternative members
_bias = (_.BIASED, _.CORRECTED)  # Bias members
_method = (_.EXACT, _.ASYMPTOTIC)  # Method members
# _samples.py: enum members and the generated public tables.
_censoring = (_.RIGHT, _.LEFT, _.LOGRANK, _.GEHAN)  # Censoring and CensoredWeight members
_tables = (_.RECORDS, _.SAMPLES)  # tables merged into the public namespace
_dunders = (_.__name__, _.__doc__, _.__annotations__, _.__signature__)  # set on generated public functions
# Enum classes exported through __init__.pyi.
_enums = (_.Alternative, _.Bias, _.Method)
# _Sample methods reached through getattr in _make and the SAMPLES table.
_sample_methods = (
    _.kolmogorov_sf,
    _.kolmogorov_exact_sf,
    _.anderson_darling_sf,
    _.anderson_darling_sf_at,
    _.kuiper_one_sample,
    _.anderson_darling_one_sample,
    _.ks_one_sample,
    _.ks_two_sample,
    _.kuiper_two_sample,
    _.anderson_darling_k_sample,
    _.kaplan_meier,
    _.kaplan_meier_quantile,
    _.kaplan_meier_mean,
    _.kaplan_meier_interval,
    _.logrank_test,
    _.generalized_kendall,
)
