from collections.abc import Sequence
from typing import TypeAlias

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import StatsError as StatsError
from ._errors import UnknownError as UnknownError
from ._functions import Alternative as Alternative
from ._functions import Bias as Bias
from ._functions import Interval as Interval
from ._functions import Method as Method
from ._functions import TestResult as TestResult
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str

S: TypeAlias = Sequence[float]
A: TypeAlias = Alternative | int
B: TypeAlias = Bias | int
M: TypeAlias = Method | int
C: TypeAlias = bool | int
Table: TypeAlias = Sequence[Sequence[int]]

def pearson_test(x: S, y: S, alternative: A) -> TestResult: ...

pearson_test_f32 = pearson_test

def spearman_test(x: S, y: S, alternative: A, scratch: S) -> TestResult: ...

spearman_test_f32 = spearman_test

def pearson(x: S, y: S) -> float: ...

pearson_f32 = pearson

def spearman(x: S, y: S, scratch: S) -> float: ...

spearman_f32 = spearman

def kendall_tau_b(x: S, y: S) -> float: ...

kendall_tau_b_f32 = kendall_tau_b

def kendall_tau_b_merge(x: S, y: S, scratch: S) -> float: ...

kendall_tau_b_merge_f32 = kendall_tau_b_merge

def fisher_exact(table: Table, alternative: A) -> TestResult: ...

fisher_exact_f32 = fisher_exact

def fisher_conditional_odds_ratio(table: Table) -> float: ...

fisher_conditional_odds_ratio_f32 = fisher_conditional_odds_ratio

def fisher_odds_ratio_interval(table: Table, confidence: float, alternative: A) -> Interval: ...

fisher_odds_ratio_interval_f32 = fisher_odds_ratio_interval

def mann_whitney(
    x: S, y: S, alternative: A, method: M, continuity: C, scratch: S
) -> TestResult: ...

mann_whitney_f32 = mann_whitney

def mean(data: S) -> float: ...

mean_f32 = mean

def variance(data: S, bias: B) -> float: ...

variance_f32 = variance

def skewness(data: S, bias: B) -> float: ...

skewness_f32 = skewness

def kurtosis(data: S, bias: B) -> float: ...

kurtosis_f32 = kurtosis

def weighted_mean(data: S, weights: S) -> float: ...

weighted_mean_f32 = weighted_mean

def weighted_variance(data: S, weights: S) -> float: ...

weighted_variance_f32 = weighted_variance

def weighted_variance_frequency(data: S, weights: S) -> float: ...

weighted_variance_frequency_f32 = weighted_variance_frequency

def weighted_variance_reliability(data: S, weights: S) -> float: ...

weighted_variance_reliability_f32 = weighted_variance_reliability
