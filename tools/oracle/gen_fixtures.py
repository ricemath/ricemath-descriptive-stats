"""Write the fixtures of ricemath-descriptive-stats. Run from the repository root.

    nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv (f64), values_f32.tsv (f32), samples.tsv, the method
constants src/generated/consts.rs and tests/fixtures/MANIFEST. Stops when routes O and S
differ, or when a row cannot be computed. The rules of each column are in the file header.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import math
import multiprocessing
import platform
import sys
import warnings
from fractions import Fraction as Fr
from pathlib import Path
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy
from scipy import stats

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType


def _load_formulas() -> ModuleType:
    """Load tools/oracle/formulas.py (python -I does not put this folder on sys.path)."""
    spec = importlib.util.spec_from_file_location(
        "formulas", Path(__file__).resolve().parent / "formulas.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.modules["formulas"] = module
    spec.loader.exec_module(module)
    return module


fm = _load_formulas()

VERSION = "1.0"
ROOT = Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
S_TOL = mp.mpf(10) ** -20
X_DROP = 1e-6
H_REL = mp.mpf(10) ** -30
TYPES = {"f64": (53, sys.float_info.max, sys.float_info.min),
         "f32": (24, float(np.finfo(np.float32).max), float(np.finfo(np.float32).tiny))}
NUMPY_Q = {1: "inverted_cdf", 2: "averaged_inverted_cdf", 3: "closest_observation",
           4: "interpolated_inverted_cdf", 5: "hazen", 6: "weibull", 7: "linear",
           8: "median_unbiased", 9: "normal_unbiased"}
ALTS = ["two-sided", "less", "greater"]
ZEROS = ["wilcox", "pratt", "zsplit"]
P_GRID = [0.0, 1e-300, 0.01, 0.1, 0.25, 0.3, 0.5, 0.7, 0.75, 0.9, 0.99, 1.0 - 2.0**-53, 1.0]
PROPS = [0.0, 0.1, 0.2, 0.25, 0.3, 0.45, 0.49]
# Argument names of the expected InvalidInput errors.
ARG_DATA, ARG_P, ARG_WEIGHTS, ARG_PROPORTION = "data", "p", "weights", "proportion"
ARG_TABLE, ARG_X, ARG_Y = "table", "x", "y"

# k per function (PLAN.md design point C9).
K = {"sort_values": 16, "median": 16, "rank": 16, "quantile": 16, "quantile_sorted": 16,
     "iqr": 16, "mean": 16, "variance": 16, "skewness": 64, "kurtosis": 64,
     "weighted_mean": 16, "weighted_variance": 64, "trimmed_mean": 16, "winsorized_mean": 16,
     "hodges_lehmann": 16, "mad": 16, "mad_normal": 16, "sn": 16, "qn": 16,
     "mann_whitney": 64, "wilcoxon": 64, "fisher_exact": 64, "pearson": 64, "spearman": 16,
     "kendall_tau_b": 16}


def _rng(seed: int) -> np.random.Generator:
    return np.random.Generator(np.random.PCG64(seed))


def _f32(values: np.ndarray) -> list[float]:
    """Round to f32 values (the data of most samples are f32 values, exact in both files)."""
    return [float(v) for v in np.asarray(values, dtype=np.float32)]


def make_samples() -> dict[str, list[float]]:
    """Every sample by name. A pair has the names '<pair>.x' and '<pair>.y'."""
    s: dict[str, list[float]] = {
        "one": [3.5], "two": [2.0, -1.0], "three": [1.0, 4.0, 2.5],
        "five": _f32(_rng(11).normal(5.0, 2.0, 5)),
        "ten": [7.0, 2.0, 10.0, 4.0, 1.0, 9.0, 3.0, 6.0, 8.0, 5.0],
        "normal_a": _f32(_rng(12).normal(10.0, 2.0, 50)),
        "normal_b": _f32(_rng(13).normal(0.0, 1.0, 200)),
        "ties": [float(v) for v in _rng(14).integers(0, 6, 30)],
        "negzero": [0.0, -0.0, 1.0, -0.0, -1.0, 0.0],
        "offset": [1e8 + float(v) for v in _rng(15).normal(0.0, 1.0, 40)],
        "big": [float(v) * 1e200 for v in _rng(16).normal(0.0, 1.0, 20)],
        "tiny": [float(v) * 1e-200 for v in _rng(17).normal(0.0, 1.0, 20)],
        "huge": [-1.5e308, -1e308, 1e308, 1.7e308, 0.5],
        "skewed": _f32(_rng(18).lognormal(0.0, 1.5, 60)),
        "const": [2.5] * 7,
        "nan": [1.0, float("nan"), 2.0], "inf": [1.0, float("inf"), 2.0],
    }
    for name in ("five", "ten", "normal_a", "ties"):
        s["sorted_" + name] = sorted(s[name])
    pairs = {
        "mw_a": (_rng(21).normal(0, 1, 8), _rng(22).normal(0.8, 1, 9)),
        "mw_b": (_rng(23).normal(0, 1, 20), _rng(24).normal(0.5, 1, 25)),
        "mw_big": (_rng(25).normal(0, 1, 60), _rng(26).normal(0.3, 1, 70)),
        "mw_ties": (_rng(27).integers(0, 7, 15), _rng(28).integers(1, 8, 12)),
        "mw_small": ([1.0], [2.0, 3.0]),
        "mw_const": ([1.0, 1.0, 1.0], [1.0, 1.0]),
        "cor_a": (_rng(31).normal(0, 1, 30), None),
        "cor_ties": (_rng(33).integers(0, 5, 25), _rng(34).integers(0, 4, 25)),
        "cor_offset": (1e8 + _rng(35).normal(0, 1, 40), None),
        "cor_const": ([1.0, 2.0, 3.0, 4.0, 5.0], [7.0] * 5),
        "cor_two": ([1.0, 2.0], [5.0, 3.0]),
        "cor_len": ([1.0, 2.0, 3.0], [1.0, 2.0, 3.0, 4.0]),
        "w_int": (_rng(41).normal(3, 1, 12), _rng(42).integers(0, 5, 12)),
        "w_frac": (_rng(43).normal(-2, 3, 20), _rng(44).uniform(0, 1, 20)),
        "w_offset": (1e8 + _rng(45).normal(0, 1, 40), _rng(46).uniform(0.5, 2, 40)),
        "w_zero": ([1.0, 2.0, 3.0], [0.0, 0.0, 0.0]),
        "w_neg": ([1.0, 2.0, 3.0], [1.0, -0.5, 1.0]),
        "w_len": ([1.0, 2.0, 3.0], [1.0, 1.0]),
    }
    for name, (x, y) in pairs.items():
        if name == "cor_offset":
            xs = [float(v) for v in x]
            s[name + ".x"] = xs
            s[name + ".y"] = [-0.5 * v + float(e) for v, e in
                              zip(xs, _rng(36).normal(0, 1, 40), strict=True)]
        elif name == "w_offset":
            s[name + ".x"] = [float(v) for v in x]
            s[name + ".y"] = _f32(y)
        elif name == "cor_a":
            xs = _f32(x)
            s[name + ".x"] = xs
            s[name + ".y"] = _f32(0.6 * np.asarray(xs) + _rng(32).normal(0, 0.8, 30))
        else:
            s[name + ".x"] = _f32(x)
            s[name + ".y"] = _f32(y)
    xs = _f32(_rng(37).normal(0, 1, 10))
    s["cor_perfect.x"], s["cor_perfect.y"] = xs, [2.0 * v + 1.0 for v in xs]
    s["cor_neg.x"], s["cor_neg.y"] = xs, [-3.0 * v for v in xs]
    s["wx_a"] = _f32(_rng(51).normal(0.5, 1, 12))
    s["wx_b"] = _f32(_rng(52).normal(-0.3, 1, 20))
    s["wx_zeros"] = [float(v) for v in _rng(53).integers(-4, 5, 25)]
    s["wx_big"] = _f32(_rng(54).normal(0.2, 1, 60))
    s["wx_zero_only"] = [0.0, 0.0, 0.0]
    s["wx_one"] = [1.5]
    return s


# Which samples each function family uses.
ORDER = ["one", "two", "three", "five", "ten", "ties", "negzero", "normal_a", "huge", "offset",
         "big", "tiny"]
MOMENT = ["one", "two", "three", "five", "ten", "ties", "negzero", "normal_a", "normal_b",
          "offset", "big", "tiny", "skewed", "const"]
SCALE = ["two", "three", "five", "ten", "ties", "negzero", "normal_a", "normal_b", "offset",
         "skewed", "const", "huge", "big"]
BAD = ["nan", "inf"]


def rounded(values: list[float], typ: str) -> list[float]:
    """Return the data of a file: binary64 values, or rounded to f32 (inf above the f32 range)."""
    if typ == "f64":
        return list(values)
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        return [float(v) for v in np.asarray(values, dtype=np.float64).astype(np.float32)]


def round_arg(v: float, typ: str) -> float:
    """Return an argument of a file, rounded like the data."""
    return rounded([v], typ)[0]


# Section: conditions (scales).


def mp_list(values: list[float]) -> list[mp.mpf]:
    """Return inputs as mpmath numbers (exact: 60 digits hold every binary64 value used here)."""
    return [mp.mpf(v) for v in values]


def cond(fun: Callable, lists: list[list[mp.mpf]]) -> mp.mpf:
    """|f| + sum over every data value v of |v df/dv| (forward difference, h = 1e-30 |v|)."""
    base = fun(lists)
    total = abs(base)
    for li, lst in enumerate(lists):
        for i, v in enumerate(lst):
            if v == 0:
                continue
            h = abs(v) * H_REL
            moved = [list(x) for x in lists]
            moved[li][i] = v + h
            total += abs(v * (fun(moved) - base) / h)
    return total


def mp_moment(fun: str, bias: int) -> Callable:
    """Return a smooth mpmath form of a moment function of one list (for the condition)."""
    def f(lists: list[list[mp.mpf]]) -> mp.mpf:
        x = lists[0]
        n = len(x)
        m = mp.fsum(x) / n
        d = [v - m for v in x]
        m2, m3, m4 = (mp.fsum(v**k for v in d) / n for k in (2, 3, 4))
        if fun == "mean":
            return m
        if fun == "variance":
            return m2 * n / (n - 1) if bias else m2
        if fun == "skewness":
            g1 = m3 / m2**1.5
            return g1 * mp.sqrt(n * (n - 1)) / (n - 2) if bias else g1
        g2 = m4 / m2**2 - 3
        return ((n + 1) * g2 + 6) * (n - 1) / ((n - 2) * (n - 3)) if bias else g2
    return f


def mp_weighted(fun: str) -> Callable:
    """Return the weighted mean or variance of [data, weights] in mpmath."""
    def f(lists: list[list[mp.mpf]]) -> mp.mpf:
        x, w = lists
        sw = mp.fsum(w)
        m = mp.fsum(a * b for a, b in zip(w, x, strict=True)) / sw
        if fun == "weighted_mean":
            return m
        return mp.fsum(a * (b - m) ** 2 for a, b in zip(w, x, strict=True)) / sw
    return f


def mp_pearson(lists: list[list[mp.mpf]]) -> mp.mpf:
    """Pearson's r in mpmath."""
    x, y = lists
    mx, my = mp.fsum(x) / len(x), mp.fsum(y) / len(y)
    sxy = mp.fsum((a - mx) * (b - my) for a, b in zip(x, y, strict=True))
    sxx = mp.fsum((a - mx) ** 2 for a in x)
    syy = mp.fsum((b - my) ** 2 for b in y)
    return sxy / mp.sqrt(sxx * syy)


def max_abs(values: list[float]) -> mp.mpf:
    """Return the largest magnitude of the data."""
    return max((abs(mp.mpf(v)) for v in values), default=mp.mpf(0))


def q_slope(x: list[Fr], p: Fr, kind: int) -> mp.mpf:
    """|p dQ/dp| of a continuous quantile type (0 for the types 1 to 3)."""
    if kind <= 3 or p == 0:
        return mp.mpf(0)
    h = Fr(1, 2**80)
    if p + h <= 1:
        slope = (fm.quantile_o(x, p + h, kind) - fm.quantile_o(x, p, kind)) / h
    else:
        slope = (fm.quantile_o(x, p, kind) - fm.quantile_o(x, p - h, kind)) / h
    return abs(fm.mpf(p * slope))


# Section: one computation.


class Result:
    """The values of one call: field -> (o, s, scale, x)."""

    def __init__(self) -> None:
        """Start empty."""
        self.fields: dict[str, tuple] = {}

    def add(self, field: str, o: object, s: object, scale: object, x: float | None) -> None:
        """Add one field."""
        self.fields[field] = (fm.mpf(o) if isinstance(o, Fr) else mp.mpf(o),
                              fm.mpf(s) if isinstance(s, Fr) else mp.mpf(s),
                              mp.mpf(scale), x)


def _x(call: Callable) -> float | None:
    """Return a route X value, or None when the call fails or is not finite."""
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            v = float(call())
    except (ValueError, TypeError, ZeroDivisionError, FloatingPointError):
        return None
    return v if math.isfinite(v) else None


def run(fun: str, data: list[list[float]], a: list[float], digits: int) -> Result:
    """Route O, route S, the scale and route X of one call; raises the expected error."""
    if fun in ("sort_values", "median", "rank"):
        return _order(fun, data[0], a)
    if fun in ("quantile", "quantile_sorted", "iqr"):
        return _quantile(fun, data[0], a)
    if fun in ("mean", "variance", "skewness", "kurtosis"):
        return _moment(fun, data[0], a)
    if fun in ("weighted_mean", "weighted_variance"):
        return _weighted(fun, data[0], data[1])
    if fun in ("trimmed_mean", "winsorized_mean", "hodges_lehmann"):
        return _location(fun, data[0], a)
    return _run_tests(fun, data, a, digits)


def _run_tests(fun: str, data: list[list[float]], a: list[float], digits: int) -> Result:
    """Route O, route S and route X of the scale, test and correlation functions."""
    if fun in ("mad", "mad_normal", "sn", "qn"):
        return _scale(fun, data[0])
    if fun == "mann_whitney":
        return _mann_whitney(data, a, digits)
    if fun == "wilcoxon":
        return _wilcoxon(data[0], a, digits)
    if fun == "fisher_exact":
        return _fisher(a, digits)
    return _correlation(fun, data, digits)


def _order(fun: str, data: list[float], a: list[float]) -> Result:
    x = fm.check_data(data, 0 if fun == "sort_values" else 1)
    r = Result()
    big = max_abs(data)
    if fun == "sort_values":
        s_sorted = [fm.select_kth(x, i) for i in range(len(x))]
        for i, (o, s) in enumerate(zip(sorted(x), s_sorted, strict=True)):
            r.add(str(i), o, s, big, float(np.sort(np.asarray(data))[i]))
    elif fun == "median":
        r.add("-", fm.median_o(x), fm.median_s(x), big, _x(lambda: np.median(data)))
    else:
        method = fm.TIES[int(a[0])]
        xs = stats.rankdata(data, method=method)
        for i, (o, s) in enumerate(zip(fm.rank_o(x, method), fm.rank_s(x, method),
                                       strict=True)):
            r.add(str(i), o, s, abs(fm.mpf(o)), float(xs[i]))
    return r


def _quantile(fun: str, data: list[float], a: list[float]) -> Result:
    x = fm.check_data(data, 1)
    if fun == "quantile_sorted" and x != sorted(x):
        raise fm.InvalidError(ARG_DATA)
    r = Result()
    big = max_abs(data)
    if fun == "iqr":
        kind = int(a[0])
        q1, q3 = Fr(1, 4), Fr(3, 4)
        o = fm.quantile_o(x, q3, kind) - fm.quantile_o(x, q1, kind)
        s = fm.quantile_s(x, q3, kind) - fm.quantile_s(x, q1, kind)
        scale = big + q_slope(x, q1, kind) + q_slope(x, q3, kind)
        method = NUMPY_Q[kind]
        r.add("-", o, s, scale, _x(lambda: np.quantile(data, 0.75, method=method)
                                    - np.quantile(data, 0.25, method=method)))
        return r
    p, kind = a[0], int(a[1])
    if not (math.isfinite(p) and 0 <= p <= 1):
        raise fm.InvalidError(ARG_P)
    pf = Fr(p)
    r.add("-", fm.quantile_o(x, pf, kind), fm.quantile_s(x, pf, kind),
          big + q_slope(x, pf, kind),
          _x(lambda: np.quantile(data, p, method=NUMPY_Q[kind])))
    return r


def _moment(fun: str, data: list[float], a: list[float]) -> Result:
    bias = int(a[0]) if a else 0
    need = {"mean": 1, "variance": 2, "skewness": 3, "kurtosis": 4}[fun] if bias else 1
    x = fm.check_data(data, need)
    o = fm.moment_o(fun, x, bias)
    s = fm.moment_s(fun, x, bias)
    scale = abs(o) if len(set(x)) == 1 else cond(mp_moment(fun, bias), [mp_list(data)])
    xb = not bias
    calls = {
        "mean": lambda: stats.describe(data).mean,
        "variance": lambda: np.var(data, ddof=bias),
        "skewness": lambda: stats.skew(data, bias=xb),
        "kurtosis": lambda: stats.kurtosis(data, fisher=True, bias=xb),
    }
    r = Result()
    r.add("-", o, s, scale, _x(calls[fun]))
    return r


def _weighted(fun: str, data: list[float], weights: list[float]) -> Result:
    x = fm.check_data(data, 1)
    if len(weights) != len(data) or not all(math.isfinite(v) and v >= 0 for v in weights):
        raise fm.InvalidError(ARG_WEIGHTS)
    w = fm.exact(weights)
    if sum(w) <= 0:
        raise fm.InvalidError(ARG_WEIGHTS)
    o = fm.weighted_o(fun, x, w)
    s = fm.weighted_s(fun, x, w)
    scale = cond(mp_weighted(fun), [mp_list(data), mp_list(weights)])

    def xcall() -> float:
        m = np.average(data, weights=weights)
        if fun == "weighted_mean":
            return m
        return np.average((np.asarray(data) - m) ** 2, weights=weights)

    r = Result()
    r.add("-", o, s, scale, _x(xcall))
    return r


def _location(fun: str, data: list[float], a: list[float]) -> Result:
    x = fm.check_data(data, 1)
    r = Result()
    big = max_abs(data)
    if fun == "hodges_lehmann":
        r.add("-", fm.hodges_lehmann_o(x), fm.hodges_lehmann_s(x), big,
              _x(lambda: np.median([(data[i] + data[j]) / 2 for i in range(len(data))
                                    for j in range(i, len(data))])))
        return r
    prop = a[0]
    if not (math.isfinite(prop) and 0 <= prop < 0.5):
        raise fm.InvalidError(ARG_PROPORTION)
    pf = Fr(prop)
    if fun == "trimmed_mean":
        r.add("-", fm.trimmed_o(x, pf), fm.trimmed_s(x, pf), big,
              _x(lambda: stats.trim_mean(data, prop)))
    else:
        r.add("-", fm.winsorized_o(x, pf), fm.winsorized_s(x, pf), big,
              _x(lambda: stats.mstats.winsorize(np.asarray(data), limits=(prop, prop)).mean()))
    return r


def _scale(fun: str, data: list[float]) -> Result:
    x = fm.check_data(data, 2 if fun in ("sn", "qn") else 1)
    big = max_abs(data)
    r = Result()
    if fun in ("mad", "mad_normal"):
        o, s = fm.mad_o(x), fm.mad_s(x)
        if fun == "mad":
            r.add("-", o, s, big, _x(lambda: stats.median_abs_deviation(data, scale=1.0)))
        else:
            c = CONSTS["MAD_NORMAL"][0]
            r.add("-", fm.mpf(o) * c, fm.mpf(s) * c, big * c,
                  _x(lambda: stats.median_abs_deviation(data, scale="normal")))
        return r
    c = CONSTS["SN_NORMAL" if fun == "sn" else "QN_NORMAL"][0]
    o = fm.sn_raw_o(x) if fun == "sn" else fm.qn_raw_o(x)
    s = fm.sn_raw_s(x) if fun == "sn" else fm.qn_raw_s(x)
    r.add("-", fm.mpf(o) * c, fm.mpf(s) * c, 2 * big * c, None)
    return r


def _test_result(r: Result, stat: tuple, p: tuple, z: mp.mpf | None) -> Result:
    """Add the fields statistic and p_value: stat = (o, s, x), p = (o, s, x)."""
    so, ss, sx = stat
    r.add("statistic", so, ss, abs(fm.mpf(so)), sx)
    po, ps, px = p
    scale = po if z is None else po * (1 + z**2)
    r.add("p_value", po, ps, scale, px)
    return r


def _mann_whitney(data: list[list[float]], a: list[float], digits: int) -> Result:
    xd, yd = data
    x = fm.check_data(xd, 1, "x")
    y = fm.check_data(yd, 1, "y")
    alt, method, cont = int(a[0]), int(a[1]), int(a[2])
    opts = fm.RankOpts(alt, method, cont, digits)
    uo, po, z = fm.mann_whitney(x, y, opts, "O")
    us, ps, _ = fm.mann_whitney(x, y, opts, "S")
    res = _xtest(lambda: stats.mannwhitneyu(
        xd, yd, alternative=ALTS[alt], method="exact" if method == 0 else "asymptotic",
        use_continuity=bool(cont)))
    return _test_result(Result(), (uo, us, res[0]), (po, ps, res[1]), z)


def _xtest(call: Callable) -> tuple[float | None, float | None]:
    try:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            res = call()
    except (ValueError, TypeError, ZeroDivisionError):
        return None, None
    return _x(lambda: res.statistic), _x(lambda: res.pvalue)


def _wilcoxon(data: list[float], a: list[float], digits: int) -> Result:
    d = fm.check_data(data, 1)
    zero, alt, method, cont = (int(v) for v in a[:4])
    opts = fm.RankOpts(alt, method, cont, digits)
    to, po, z = fm.wilcoxon(d, zero, opts, "O")
    ts, ps, _ = fm.wilcoxon(d, zero, opts, "S")
    res = _xtest(lambda: stats.wilcoxon(
        data, zero_method=ZEROS[zero], correction=bool(cont), alternative=ALTS[alt],
        method="exact" if method == 0 else "asymptotic"))
    sx = res[0] if alt != 0 else None
    return _test_result(Result(), (to, ts, sx), (po, ps, res[1]), z)


def _fisher(a: list[float], digits: int) -> Result:
    table = [int(v) for v in a[:4]]
    alt = int(a[4])
    if sum(table) >= 2**digits:
        raise fm.InvalidError(ARG_TABLE)
    odds_o, po, lsum = fm.fisher(table, alt, "O")
    odds_s, ps, _ = fm.fisher(table, alt, "S")
    t2 = [[table[0], table[1]], [table[2], table[3]]]
    res = _xtest(lambda: stats.fisher_exact(t2, alternative=ALTS[alt]))
    r = Result()
    if odds_o is not None:
        r.add("statistic", odds_o, odds_s, abs(odds_o), res[0])
    r.add("p_value", po, ps, po * (1 + lsum), res[1])
    return r


def _correlation(fun: str, data: list[list[float]], digits: int) -> Result:
    xd, yd = data
    x = fm.check_data(xd, 2, "x")
    if len(yd) != len(xd):
        raise fm.InvalidError(ARG_Y)
    y = fm.check_data(yd, 2, "y")
    if fun == "kendall_tau_b" and len(x) * (len(x) - 1) // 2 >= 2**digits:
        raise fm.InvalidError(ARG_X)
    r = Result()
    if fun == "pearson":
        o = fm.pearson_o(x, y)
        r.add("-", o, fm.pearson_s(x, y), cond(mp_pearson, [mp_list(xd), mp_list(yd)]),
              _x(lambda: stats.pearsonr(xd, yd).statistic))
    elif fun == "spearman":
        o = fm.spearman(x, y, "O")
        r.add("-", o, fm.spearman(x, y, "S"), abs(o),
              _x(lambda: stats.spearmanr(xd, yd).statistic))
    else:
        o = fm.kendall(x, y, "O")
        r.add("-", o, fm.kendall(x, y, "S"), abs(o),
              _x(lambda: stats.kendalltau(xd, yd, variant="b").statistic))
    return r


# Section: the plan of the rows.

ONE_SAMPLE = {"sort_values", "median", "rank", "quantile", "quantile_sorted", "iqr", "mean",
              "variance", "skewness", "kurtosis", "trimmed_mean", "winsorized_mean",
              "hodges_lehmann", "mad", "mad_normal", "sn", "qn", "wilcoxon"}


def calls() -> list[tuple[str, list[str], list[float]]]:
    """Every call of the fixtures: (function, sample names, numeric arguments)."""
    out: list[tuple[str, list[str], list[float]]] = []

    def add(fun: str, names: list[str], args: list[float]) -> None:
        out.append((fun, names, args))

    _order_calls(add)
    _quantile_calls(add)
    _moment_calls(add)
    for name in ["w_int", "w_frac", "w_offset", "w_zero", "w_neg", "w_len"]:
        for fun in ("weighted_mean", "weighted_variance"):
            add(fun, [name + ".x", name + ".y"], [])
    for fun in ("weighted_mean", "weighted_variance"):
        add(fun, ["nan", "w_len.x"], [])
    _trim_calls(add)
    for name in [*ORDER, "normal_b", "empty", *BAD]:
        add("hodges_lehmann", [name], [])
    for fun in ("mad", "mad_normal", "sn", "qn"):
        for name in [*SCALE, "one", "empty", *BAD]:
            add(fun, [name], [])
    _test_calls(add)
    return out


def _order_calls(add: Callable) -> None:
    for name in ["one", "three", "five", "ten", "ties", "negzero", "huge", "normal_a", *BAD]:
        add("sort_values", [name], [])
    for name in [*ORDER, "empty", *BAD]:
        add("median", [name], [])
    for name in ["one", "three", "ten", "ties", "negzero", "empty", *BAD]:
        for t in range(5):
            add("rank", [name], [float(t)])


def _trim_calls(add: Callable) -> None:
    for fun in ("trimmed_mean", "winsorized_mean"):
        for name in ["one", "two", "five", "ten", "ties", "normal_a", "skewed", "offset", "huge"]:
            for prop in PROPS:
                add(fun, [name], [prop])
        for prop in [0.5, -0.1, float("nan")]:
            add(fun, ["ten"], [prop])
        add(fun, ["empty"], [0.1])
        add(fun, ["nan"], [0.1])


def _quantile_calls(add: Callable) -> None:
    _quantile_grid(add)
    for fun in ("quantile", "quantile_sorted"):
        for p in [float("nan"), -0.25, 1.5, float("inf")]:
            add(fun, ["sorted_ten"], [p, 7.0])
        for name in ["empty", *BAD]:
            add(fun, [name], [0.5, 7.0])
    add("quantile_sorted", ["ten"], [0.5, 7.0])
    for name in ["empty", *BAD]:
        add("iqr", [name], [7.0])


def _quantile_grid(add: Callable) -> None:
    for name in ["one", "two", "five", "ten", "ties", "negzero", "normal_a", "huge", "offset"]:
        for kind in range(1, 10):
            for p in P_GRID:
                add("quantile", [name], [p, float(kind)])
            add("iqr", [name], [float(kind)])
    for name in ["sorted_five", "sorted_ten", "sorted_normal_a", "sorted_ties", "one"]:
        for kind in range(1, 10):
            for p in P_GRID:
                add("quantile_sorted", [name], [p, float(kind)])


def _moment_calls(add: Callable) -> None:
    for name in [*MOMENT, "empty", *BAD]:
        add("mean", [name], [])
        for fun in ("variance", "skewness", "kurtosis"):
            for bias in (0.0, 1.0):
                add(fun, [name], [bias])


def _test_calls(add: Callable) -> None:
    _rank_test_calls(add)
    for table in TABLES:
        for alt in range(3):
            add("fisher_exact", [], [*map(float, table), float(alt)])
    for fun in ("pearson", "spearman", "kendall_tau_b"):
        for name in ["cor_a", "cor_ties", "cor_offset", "cor_const", "cor_two", "cor_len",
                     "cor_perfect", "cor_neg"]:
            add(fun, [name + ".x", name + ".y"], [])
        add(fun, ["nan", "three"], [])
        add(fun, ["one", "one"], [])


def _rank_test_calls(add: Callable) -> None:
    for name in ["mw_a", "mw_b", "mw_big", "mw_ties", "mw_small", "mw_const"]:
        for alt in range(3):
            for method in range(2):
                for cont in range(2):
                    add("mann_whitney", [name + ".x", name + ".y"],
                        [float(alt), float(method), float(cont)])
    add("mann_whitney", ["empty", "mw_a.y"], [0.0, 1.0, 1.0])
    add("mann_whitney", ["mw_a.x", "nan"], [0.0, 1.0, 1.0])
    _wilcoxon_calls(add)


def _wilcoxon_calls(add: Callable) -> None:
    for name in ["wx_a", "wx_b", "wx_zeros", "wx_big", "wx_zero_only", "wx_one"]:
        for zero in range(3):
            for alt in range(3):
                for method in range(2):
                    for cont in range(2):
                        add("wilcoxon", [name],
                            [float(zero), float(alt), float(method), float(cont)])
    for name in ["empty", *BAD]:
        add("wilcoxon", [name], [0.0, 0.0, 1.0, 0.0])


TABLES = [[1, 9, 11, 3], [8, 2, 1, 5], [0, 5, 5, 0], [3, 3, 3, 3], [1, 2, 2, 1],
          [10, 0, 0, 10], [0, 0, 0, 0], [0, 0, 5, 5], [0, 10, 0, 10], [2, 7, 8, 2],
          [100, 200, 300, 400], [1000, 20, 25, 1100], [500, 500, 490, 510],
          [7, 12, 0, 3], [3, 16_777_215, 2, 1], [2**52, 2**52, 0, 1]]


# Section: rows.

DATA: dict[str, list[float]] = {}


def _init(data: dict[str, list[float]]) -> None:
    DATA.clear()
    DATA.update(data)
    if not CONSTS:
        make_consts()


def compute(job: tuple) -> list[dict]:
    """All rows of one call for one type."""
    fun, names, args, typ = job
    digits, fmax, ftiny = TYPES[typ]
    data = [rounded(DATA.get(n, []), typ) for n in names]
    a = [round_arg(v, typ) for v in args]
    if fun == "fisher_exact":
        a = list(args)
    base = {"function": fun, "names": names, "args": a}
    try:
        res = run(fun, data, a, digits)
    except fm.InvalidError as e:
        return [{**base, "field": "-", "error": f"InvalidInput:{e.name}"}]
    except fm.NoValueError:
        return [{**base, "field": "-", "error": "NoValue"}]
    rows = []
    for field, (o, s, scale, x) in res.fields.items():
        row = {**base, "field": field, "error": "-", "o": o, "s": s, "scale": scale, "x": x}
        if abs(o) > fmax:
            row = {**base, "field": "-", "error": "NoValue"}
        elif o != 0 and abs(o) < ftiny:
            row = {**base, "field": field, "error": "skip"}
        rows.append(row)
    return rows


def variant(row: dict) -> str:
    """'<samples>/<field>': samples joined by '+', '-' for none."""
    names = "+".join(row["names"]) if row["names"] else "-"
    return f"{names}/{row['field']}"


def fmt(v: float) -> str:
    """Shortest round-trip text of a binary64 value."""
    return repr(float(v))


HEADER_COLUMNS = "function\tvariant\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx"


def type_rows(rows: list[dict], typ: str) -> tuple[list[str], dict, mp.mpf, int, dict]:
    """Return the lines of one file and its statistics.

    The statistics: the dropped counts, the worst O-S difference, the X worst ratio per
    function.
    """
    eps = 2.0 ** -(TYPES[typ][0] - 1)
    lines, dropped, s_worst, s_count, x_worst = [], {}, mp.mpf(0), 0, {}
    for r in rows:
        if r["error"] == "skip":
            dropped["below the smallest normal value"] = dropped.get(
                "below the smallest normal value", 0) + 1
            continue
        args = [fmt(v) for v in r["args"]] + ["-"] * (5 - len(r["args"]))
        head = [r["function"], variant(r), *args, r["error"]]
        if r["error"] != "-":
            lines.append("\t".join([*head, "-", "-", "-", str(K[r["function"]]), "-"]))
            continue
        o, s, scale, x = r["o"], r["s"], r["scale"], r["x"]
        diff = abs(o - s)
        tol = S_TOL * scale
        if diff > tol:
            msg = f"routes O and S differ: {r['function']} {variant(r)} {r['args']} {o} {s}"
            raise SystemExit(msg)
        if scale > 0:
            s_worst = max(s_worst, diff / scale)
            s_count += 1
        if x is not None:
            if abs(x - o) > X_DROP * scale or (scale == 0 and x != o):
                dropped[f"x of {r['function']}"] = dropped.get(f"x of {r['function']}", 0) + 1
                x = None
            elif scale > 0:
                ratio = float(abs(x - o) / (eps * scale))
                x_worst[r["function"]] = max(x_worst.get(r["function"], 0.0), ratio)
        lines.append("\t".join([*head, fmt(float(o)), mp.nstr(o, 30), fmt(float(scale)),
                                str(K[r["function"]]), "-" if x is None else fmt(x)]))
    return lines, dropped, s_worst, s_count, x_worst


def header(typ: str, n: int, stats_o_s: tuple[mp.mpf, int, dict], date: str) -> str:
    """Return the header lines of a value file; stats_o_s = (s_worst, s_count, dropped)."""
    s_worst, s_count, dropped = stats_o_s
    lines = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
         f"python {platform.python_version()}; mpmath {mp.__version__}; "
         f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
        f"# file: {typ} values of every function of the plan; {n} rows",
        ("# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the data and the arguments of the f32 "
         "file are rounded to f32 (a value above the f32 range becomes infinite) and the oracle "
         "is computed at the rounded inputs; o is the nearest binary64 value of route O (exact "
         "rationals, mpmath at 60 digits for a root or an error function); o_dec: 30 digits"),
        ("# columns: function variant a1 .. a5 error o o_dec scale k x. variant is "
         "<samples>/<field>: samples of samples.tsv joined by '+' ('-': none; 'empty': the "
         "empty slice); field '-' (a number), an index from 0 (sort_values, rank), statistic "
         "or p_value (a test). a1 .. a5 are the numeric arguments after the slices in the "
         "order of the signature ('-': none); an option is its code (tests/common/mod.rs)"),
        ("# error: '-' (a value), NoValue (Error::NoValue; also a value above the largest finite "
         "value of the type) or InvalidInput:<name> (Error::InvalidInput with that name)"),
        ("# route O check: |y - o| <= k * eps * scale (scale 0: y must equal o). scale: order "
         "statistics, quantiles, robust location and scale: the largest |x_i| (times the "
         "consistency constant; quantiles add |p dQ/dp|); moments, weighted moments, pearson: "
         "|o| + sum over the data and weights v of |v do/dv|; ranks, rank statistics, "
         "spearman, kendall, odds ratio, exact p-values: |o|; normal approximation p-values: "
         "o (1 + z^2); fisher p-values: o (1 + sum of |ln Gamma| of the 9 factorials)"),
        ("# k per function: " + ", ".join(f"{f} {k}" for f, k in K.items())),
        ("# x (route X): numpy 'quantile', 'median', 'var', 'average', 'sort', scipy.stats "
         "'rankdata', 'describe', 'skew', 'kurtosis', 'trim_mean', 'mstats.winsorize', "
         "'median_abs_deviation', 'mannwhitneyu', 'wilcoxon' (statistic of one-sided calls "
         "only), 'fisher_exact', 'pearsonr', 'spearmanr', 'kendalltau' in float64; sn, qn: none. "
         "'-': none, or dropped (farther than 1e-6 * scale from o); check |y - x| <= k * eps * "
         "scale + |x - o|"),
        (f"# largest difference of routes O and S in units of scale: {float(s_worst):.2e} over "
         f"{s_count} rows (the generator stops above 1e-20)"),
        "# rows not written or x dropped: " + (", ".join(f"{k}: {v}" for k, v in
                                                       sorted(dropped.items())) or "none"),
    ]
    return "\n".join(lines) + "\n" + HEADER_COLUMNS + "\n"


def rust_lit(v: float) -> str:
    """Return a shortest round-trip f64 literal with `_` between groups of 3 digits."""
    text = repr(v)
    mant, _, exp = text.partition("e")
    whole, _, frac = mant.partition(".")
    out = whole
    if frac:
        out += "." + "_".join(frac[i:i + 3] for i in range(0, len(frac), 3))
    return out + (f"e{exp}" if exp else "")


CONSTS: dict[str, tuple] = {}


def make_consts() -> None:
    """Return the normal consistency constants, two routes each."""
    for name, fun in (("MAD_NORMAL", fm.mad_constant), ("SN_NORMAL", fm.sn_constant),
                      ("QN_NORMAL", fm.qn_constant)):
        o, s = fun()
        if abs(o - s) > S_TOL * abs(o):
            msg = f"constant {name}: routes differ {o} {s}"
            raise SystemExit(msg)
        CONSTS[name] = (o, s)


def consts_rs() -> str:
    """Return src/generated/consts.rs."""
    docs = {
        "MAD_NORMAL": "`1 / Phi^-1(3/4)`: the median absolute deviation times this constant "
                      "estimates the standard deviation of normal data",
        "SN_NORMAL": "`1 / t0` with `Phi(x0 + t0) - Phi(x0 - t0) = 1/2`, `x0 = Phi^-1(3/4)`: "
                     "the asymptotic normal consistency constant of `Sn`",
        "QN_NORMAL": "`1 / (sqrt(2) Phi^-1(5/8))`: the asymptotic normal consistency constant "
                     "of `Qn`",
    }
    lines = ["// Generated by tools/oracle/gen_fixtures.py (mpmath). Do not edit: the MANIFEST",
             "// holds the sha256 of this file.", ""]
    for name, (o, _) in CONSTS.items():
        lines += [f"/// {docs[name]}; the nearest `f64` of {mp.nstr(o, 30)}.",
                  f"pub const {name}: f64 = {rust_lit(float(o))};", ""]
    return "\n".join(lines[:-1]) + "\n"


def main() -> None:
    """Make every fixture file and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--procs", type=int, default=8)
    args = ap.parse_args()
    make_consts()
    data = make_samples()
    _init(data)
    with (FIX / "samples.tsv").open("w", encoding="utf-8") as out:
        out.write(f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {args.date}\n")
        out.write("# the data of each sample (binary64 values; most are f32 values), in the order "
                  "of the index; the draws (numpy PCG64 seeds) are in "
                  "tools/oracle/gen_fixtures.py; the sample 'empty' has no rows\n")
        out.write("sample\tindex\tvalue\n")
        n_samples = 0
        for name, vals in data.items():
            for i, v in enumerate(vals):
                out.write(f"{name}\t{i}\t{fmt(v)}\n")
                n_samples += 1
    jobs = calls()
    manifest = []
    with multiprocessing.Pool(args.procs, initializer=_init, initargs=(data,)) as pool:
        for typ, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
            done = pool.map(compute, [(f, n, a, typ) for f, n, a in jobs], chunksize=4)
            rows = [r for group in done for r in group]
            lines, dropped, s_worst, s_count, x_worst = type_rows(rows, typ)
            text = header(typ, len(lines), (s_worst, s_count, dropped), args.date)
            (FIX / name).write_text(text + "\n".join(lines) + "\n", encoding="utf-8")
            manifest.append((FIX / name, len(lines)))
            print(f"{name}: {len(lines)} rows; x worst / eps scale:",
                  {k: round(v, 2) for k, v in sorted(x_worst.items())})
            print(f"  dropped: {dropped}")
    manifest.append((FIX / "samples.tsv", n_samples))
    consts = ROOT / "src" / "generated" / "consts.rs"
    consts.write_text(consts_rs(), encoding="utf-8")
    manifest += [(consts, 0), (ROOT / "tools/oracle/formulas.py", 0),
                 (ROOT / "tools/oracle/gen_fixtures.py", 0)]
    out = [("# sha256 of each fixture file, of the method constants and of the generator "
            "sources; rows = data rows (0 for a source file). Written by "
            "tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py.")]
    for path, n in manifest:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        out.append(f"{digest}  {n}  {path.relative_to(ROOT).as_posix()}")
    (FIX / "MANIFEST").write_text("\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
