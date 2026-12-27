"""Names that vulture cannot see used: public API read by other modules or by .pyi stubs.

Each name below is part of the public surface of pyrmathstats (kept by the type-completeness
task), so vulture must not report it. Run: vulture python/pyrmathstats tools/vulture_whitelist.py
"""

# _errors.py: fields set on the exception and read by user code.
position  # set in StatsError.__init__, read by callers
# _functions.py: result fields and enum members exported through __init__.pyi.
statistic, p_value, lower, upper  # TestResult and Interval fields
TWO_SIDED, LESS, GREATER  # Alternative members
BIASED, CORRECTED  # Bias members
EXACT, ASYMPTOTIC  # Method members
# _samples.py: enum members and the generated public tables.
RIGHT, LEFT, LOGRANK, GEHAN  # Censoring and CensoredWeight members
RECORDS, SAMPLES  # tables merged into the public namespace
__name__, __doc__, __annotations__, __signature__  # set on generated public functions
# Enum classes exported through __init__.pyi.
Alternative, Bias, Method
# _Sample methods reached through getattr in _make and the SAMPLES table.
kolmogorov_sf, kolmogorov_exact_sf, anderson_darling_sf, anderson_darling_sf_at
kuiper_one_sample, anderson_darling_one_sample, ks_one_sample, ks_two_sample
kuiper_two_sample, anderson_darling_k_sample, kaplan_meier, kaplan_meier_quantile
kaplan_meier_mean, kaplan_meier_interval, logrank_test, generalized_kendall
