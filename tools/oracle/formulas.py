"""Route O and route S of the ricemath-descriptive-stats oracle.

Route O: the definitions in exact rational arithmetic (fractions.Fraction of the binary inputs);
a square root or an error function in mpmath at 60 digits. Route S: a second calculation with
another algorithm (selection by counting instead of sorting, pair counting, brute force or a
recursion for the null distributions, raw power sums at 100 digits, log-gamma sums). The
generator stops when the two routes differ. No code of the crate is used here.
"""

from __future__ import annotations

import functools
import itertools
import math
from fractions import Fraction as Fr
from typing import TYPE_CHECKING, NamedTuple

import mpmath as mp

if TYPE_CHECKING:
    from collections.abc import Callable

mp.mp.dps = 60
S_DPS = 100
FISHER_REL = Fr(1, 10**7)
METHOD_NAME = "method"


class RankOpts(NamedTuple):
    """The options shared by the rank tests: alternative, method, continuity and digits."""

    alt: int
    method: int
    cont: int
    digits: int


class NoValueError(Exception):
    """Valid inputs, but no finite value (the crate gives Error::NoValue)."""


class InvalidError(Exception):
    """An input is not valid (the crate gives Error::InvalidInput with this name)."""

    def __init__(self, name: str) -> None:
        """Keep the argument name."""
        super().__init__(name)
        self.name = name


def exact(values: list[float]) -> list[Fr]:
    """Return the exact rational value of each binary input."""
    return [Fr(v) for v in values]


def check_data(values: list[float], min_len: int, name: str = "data") -> list[Fr]:
    """Return the data rule of the crate: enough values, each one finite."""
    if len(values) < min_len:
        raise InvalidError(name)
    if not all(math.isfinite(v) for v in values):
        raise InvalidError(name)
    return exact(values)


def mpf(v: Fr | float) -> mp.mpf:
    """Return a rational as an mpmath number at the working precision."""
    if isinstance(v, Fr):
        return mp.mpf(v.numerator) / v.denominator
    return mp.mpf(v)


# Section: selection (route S helper).


def select_kth(values: list[Fr], k: int) -> Fr:
    """Return the k-th smallest value (k from 0) by selection with counts, no full sort."""
    pool = list(values)
    while True:
        pivot = pool[len(pool) // 2]
        below = [v for v in pool if v < pivot]
        equal = sum(1 for v in pool if v == pivot)
        if k < len(below):
            pool = below
        elif k < len(below) + equal:
            return pivot
        else:
            k -= len(below) + equal
            pool = [v for v in pool if v > pivot]


def median_o(x: list[Fr]) -> Fr:
    """Return the median by a sort."""
    s = sorted(x)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2


def median_s(x: list[Fr]) -> Fr:
    """Return the median by selection."""
    n = len(x)
    if n % 2:
        return select_kth(x, n // 2)
    return (select_kth(x, n // 2 - 1) + select_kth(x, n // 2)) / 2


# Section: ranks.

TIES = ["average", "min", "max", "dense", "ordinal"]


def rank_o(x: list[Fr], method: str) -> list[Fr]:
    """Ranks from a sort of the positions (ties in the order of the positions)."""
    order = sorted(range(len(x)), key=lambda i: (x[i], i))
    out = [Fr(0)] * len(x)
    start, dense = 0, 0
    while start < len(order):
        end = start
        while end < len(order) and x[order[end]] == x[order[start]]:
            end += 1
        dense += 1
        for pos in range(start, end):
            out[order[pos]] = {
                "average": Fr(start + 1 + end, 2), "min": Fr(start + 1), "max": Fr(end),
                "dense": Fr(dense), "ordinal": Fr(pos + 1),
            }[method]
        start = end
    return out


def rank_s(x: list[Fr], method: str) -> list[Fr]:
    """Ranks by counting (the definitions)."""
    out = []
    for i, v in enumerate(x):
        less = sum(1 for w in x if w < v)
        equal = sum(1 for w in x if w == v)
        before = sum(1 for w in x[:i] if w == v)
        out.append({
            "average": less + Fr(equal + 1, 2), "min": Fr(less + 1), "max": Fr(less + equal),
            "dense": Fr(len({w for w in x if w < v}) + 1), "ordinal": Fr(less + before + 1),
        }[method])
    return out


# Section: quantiles (Hyndman-Fan).


def _m(kind: int, p: Fr) -> Fr:
    return {1: Fr(0), 2: Fr(0), 3: Fr(-1, 2), 4: Fr(0), 5: Fr(1, 2), 6: p, 7: 1 - p,
            8: (p + 1) / 3, 9: p / 4 + Fr(3, 8)}[kind]


def quantile_o(x: list[Fr], p: Fr, kind: int) -> Fr:
    """Hyndman-Fan type `kind`: h = n p + m, j = floor(h), g = h - j, exact."""
    s = sorted(x)
    n = len(s)
    h = n * p + _m(kind, p)
    j = math.floor(h)
    g = h - j
    if kind == 1:
        gamma = Fr(0) if g == 0 else Fr(1)
    elif kind == 2:
        gamma = Fr(1, 2) if g == 0 else Fr(1)
    elif kind == 3:
        gamma = Fr(0) if g == 0 and j % 2 == 0 else Fr(1)
    else:
        gamma = g

    def at(k: int) -> Fr:
        return s[min(max(k, 1), n) - 1]

    return (1 - gamma) * at(j) + gamma * at(j + 1)


ALPHA_BETA = {4: (Fr(0), Fr(1)), 5: (Fr(1, 2), Fr(1, 2)), 6: (Fr(0), Fr(0)),
              7: (Fr(1), Fr(1)), 8: (Fr(1, 3), Fr(1, 3)), 9: (Fr(3, 8), Fr(3, 8))}


def _quantile_s_step(kth: Callable[[int], Fr], n: int, p: Fr, kind: int) -> Fr:
    """Route S of the quantile types 1 to 3 (inverse of the empirical distribution function)."""
    if kind == 1:
        return kth(math.ceil(n * p))
    if kind == 2:
        np_ = n * p
        if np_.denominator == 1 and 1 <= np_ < n:
            return (kth(int(np_)) + kth(int(np_) + 1)) / 2
        return kth(math.ceil(np_))
    return kth(round(n * p))


def quantile_s(x: list[Fr], p: Fr, kind: int) -> Fr:
    """Return route S of a quantile.

    Types 1 to 3: the inverse of the empirical distribution function; types 4 to 9: the
    linear interpolation of the plotting positions (k - alpha) / (n + 1 - alpha - beta).
    """
    n = len(x)

    def kth(k: int) -> Fr:
        return select_kth(x, min(max(k, 1), n) - 1)

    if kind <= 3:
        return _quantile_s_step(kth, n, p, kind)
    if n == 1:
        return x[0]
    a, b = ALPHA_BETA[kind]
    pos = [(k - a) / (n + 1 - a - b) for k in range(1, n + 1)]
    if p <= pos[0]:
        return kth(1)
    if p >= pos[-1]:
        return kth(n)
    k = max(i for i in range(1, n + 1) if pos[i - 1] <= p)
    lo, hi = kth(k), kth(k + 1)
    return lo + (p - pos[k - 1]) / (pos[k] - pos[k - 1]) * (hi - lo)


# Section: moments.


def central(x: list[Fr], weights: list[Fr] | None = None) -> tuple[Fr, list[Fr]]:
    """Return the (weighted) mean and the central moments m2, m3, m4 (divided by the weight sum)."""
    w = weights or [Fr(1)] * len(x)
    sw = sum(w)
    m = sum(wi * xi for wi, xi in zip(w, x, strict=True)) / sw
    ms = [sum(wi * (xi - m) ** k for wi, xi in zip(w, x, strict=True)) / sw for k in (2, 3, 4)]
    return m, ms


def moment_o(fun: str, x: list[Fr], bias: int) -> mp.mpf:
    """Route O of mean, variance, skewness, kurtosis (bias 0: biased, 1: corrected)."""
    n = len(x)
    m, (m2, m3, m4) = central(x)
    if fun == "mean":
        return mpf(m)
    if fun == "variance":
        return mpf(m2 * n / (n - 1)) if bias else mpf(m2)
    if m2 == 0:
        raise NoValueError
    if fun == "skewness":
        g1 = mpf(m3) / mp.power(mpf(m2), 1.5)
        return g1 * mp.sqrt(n * (n - 1)) / (n - 2) if bias else g1
    g2 = m4 / m2**2 - 3
    if bias:
        g2 = ((n + 1) * g2 + 6) * (n - 1) / ((n - 2) * (n - 3))
    return mpf(g2)


def moment_s(fun: str, x: list[Fr], bias: int) -> mp.mpf:
    """Route S: raw power sums at 100 digits and the binomial expansion."""
    with mp.workdps(S_DPS):
        n = len(x)
        xs = [mpf(v) for v in x]
        r = [mp.fsum(v**k for v in xs) / n for k in range(5)]
        mean = r[1]
        m2 = r[2] - mean**2
        m3 = r[3] - 3 * mean * r[2] + 2 * mean**3
        m4 = r[4] - 4 * mean * r[3] + 6 * mean**2 * r[2] - 3 * mean**4
        if fun == "mean":
            return +mean
        if fun == "variance":
            return m2 * n / (n - 1) if bias else +m2
        if fun == "skewness":
            g1 = m3 / m2**1.5
            return g1 * mp.sqrt(n * (n - 1)) / (n - 2) if bias else g1
        g2 = m4 / m2**2 - 3
        return ((n + 1) * g2 + 6) * (n - 1) / ((n - 2) * (n - 3)) if bias else g2


def weighted_o(fun: str, x: list[Fr], w: list[Fr]) -> mp.mpf:
    """Route O of the weighted mean and the weighted (biased) variance."""
    m, (m2, _, _) = central(x, w)
    return mpf(m if fun == "weighted_mean" else m2)


def weighted_s(fun: str, x: list[Fr], w: list[Fr]) -> mp.mpf:
    """Route S: integer weights repeat the values; other weights use sum w x^2 / sum w - m^2."""
    if all(v.denominator == 1 for v in w):
        rep = [xi for xi, wi in zip(x, w, strict=True) for _ in range(int(wi))]
        return moment_s("mean" if fun == "weighted_mean" else "variance", rep, 0)
    with mp.workdps(S_DPS):
        sw = mp.fsum(mpf(v) for v in w)
        m = mp.fsum(mpf(a) * mpf(b) for a, b in zip(w, x, strict=True)) / sw
        if fun == "weighted_mean":
            return m
        return mp.fsum(mpf(a) * mpf(b) ** 2 for a, b in zip(w, x, strict=True)) / sw - m**2


# Section: robust location and scale.


def floor_count(n: int, p: Fr) -> int:
    """floor(n p), exact."""
    return math.floor(n * p)


def trimmed_o(x: list[Fr], prop: Fr) -> Fr:
    """Mean of the sorted values without k = floor(n prop) at each end."""
    s = sorted(x)
    k = floor_count(len(s), prop)
    kept = s[k:len(s) - k]
    return sum(kept) / len(kept)


def trimmed_s(x: list[Fr], prop: Fr) -> Fr:
    """(sum of all - the k smallest - the k largest) / (n - 2 k), by selection."""
    n = len(x)
    k = floor_count(n, prop)
    low = sum(select_kth(x, i) for i in range(k))
    high = sum(select_kth(x, n - 1 - i) for i in range(k))
    return (sum(x) - low - high) / (n - 2 * k)


def winsorized_o(x: list[Fr], prop: Fr) -> Fr:
    """Mean after the k smallest become x(k+1) and the k largest become x(n-k)."""
    s = sorted(x)
    n = len(s)
    k = floor_count(n, prop)
    w = [s[k]] * k + s[k:n - k] + [s[n - 1 - k]] * k
    return sum(w) / n


def winsorized_s(x: list[Fr], prop: Fr) -> Fr:
    """Mean of the values clipped to [x(k+1), x(n-k)], by selection."""
    n = len(x)
    k = floor_count(n, prop)
    lo, hi = select_kth(x, k), select_kth(x, n - 1 - k)
    return sum(min(max(v, lo), hi) for v in x) / n


def walsh(x: list[Fr]) -> list[Fr]:
    """Return the Walsh averages (x_i + x_j) / 2, i <= j."""
    return [(x[i] + x[j]) / 2 for i in range(len(x)) for j in range(i, len(x))]


def hodges_lehmann_o(x: list[Fr]) -> Fr:
    """Return the median of the Walsh averages, by a sort."""
    return median_o(walsh(x))


def hodges_lehmann_s(x: list[Fr]) -> Fr:
    """Return the median of the Walsh averages, by selection."""
    return median_s(walsh(x))


def mad_o(x: list[Fr]) -> Fr:
    """Median |x_i - median(x)| by sorts."""
    med = median_o(x)
    return median_o([abs(v - med) for v in x])


def mad_s(x: list[Fr]) -> Fr:
    """Median |x_i - median(x)| by selection."""
    med = median_s(x)
    return median_s([abs(v - med) for v in x])


def sn_raw_o(x: list[Fr]) -> Fr:
    """lomed_i himed_j |x_i - x_j| (j over all n values), by sorts."""
    n = len(x)
    inner = [sorted(abs(a - b) for b in x)[n // 2] for a in x]
    return sorted(inner)[(n + 1) // 2 - 1]


def sn_raw_s(x: list[Fr]) -> Fr:
    """lomed_i himed_j |x_i - x_j|, by selection."""
    n = len(x)
    inner = [select_kth([abs(a - b) for b in x], n // 2) for a in x]
    return select_kth(inner, (n + 1) // 2 - 1)


def qn_raw_o(x: list[Fr]) -> Fr:
    """Return the k-th smallest |x_i - x_j|, i < j, k = h (h - 1) / 2, h = floor(n / 2) + 1."""
    n = len(x)
    h = n // 2 + 1
    d = sorted(abs(x[i] - x[j]) for i in range(n) for j in range(i + 1, n))
    return d[h * (h - 1) // 2 - 1]


def qn_raw_s(x: list[Fr]) -> Fr:
    """Return the same order statistic by selection."""
    n = len(x)
    h = n // 2 + 1
    d = [abs(x[i] - x[j]) for i in range(n) for j in range(i + 1, n)]
    return select_kth(d, h * (h - 1) // 2 - 1)


# Section: normal consistency constants.


def mad_constant() -> tuple[mp.mpf, mp.mpf]:
    """1 / Phi^-1(3/4): by erfinv (O) and by a root of the normal cdf (S)."""
    o = 1 / (mp.sqrt(2) * mp.erfinv(mp.mpf(1) / 2))
    s = 1 / mp.findroot(lambda t: mp.ncdf(t) - mp.mpf(3) / 4, 0.7)
    return o, s


def sn_constant() -> tuple[mp.mpf, mp.mpf]:
    """Return the Sn constant 1 / t0 by a root finder (O) and by bisection (S).

    t0 solves Phi(x0 + t0) - Phi(x0 - t0) = 1/2 with x0 = Phi^-1(3/4): the median over X
    of med_Y |X - Y| for standard normal X, Y.
    """
    x0 = mp.sqrt(2) * mp.erfinv(mp.mpf(1) / 2)

    def f(t: mp.mpf) -> mp.mpf:
        return mp.ncdf(x0 + t) - mp.ncdf(x0 - t) - mp.mpf(1) / 2

    o = 1 / mp.findroot(f, 0.84)
    lo, hi = mp.mpf(0), mp.mpf(3)
    for _ in range(260):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if f(mid) < 0 else (lo, mid)
    return o, 1 / ((lo + hi) / 2)


def qn_constant() -> tuple[mp.mpf, mp.mpf]:
    """1 / (sqrt 2 Phi^-1(5/8)): the first quartile of |X - Y| for standard normal X, Y."""
    o = 1 / (mp.sqrt(2) * mp.sqrt(2) * mp.erfinv(mp.mpf(1) / 4))
    s = 1 / (mp.sqrt(2) * mp.findroot(lambda t: mp.ncdf(t) - mp.mpf(5) / 8, 0.3))
    return o, s


# Section: rank tests.


def binom_limit_ok(m: int, n: int, digits: int) -> bool:
    """Return the exact Mann-Whitney rule: C(m + n, m) <= 2^(digits - 2)."""
    return math.comb(m + n, m) <= 2 ** (digits - 2)


def mw_counts_o(m: int, n: int) -> list[int]:
    """Frequencies of U = 0 .. m n: the Gaussian binomial [m + n, m] by polynomial algebra."""
    poly = [1]
    for i in range(1, m + 1):
        a = n + i
        mul = [0] * (len(poly) + a)
        for k, c in enumerate(poly):
            mul[k] += c
            mul[k + a] -= c
        out = [0] * (len(mul) - i)
        rem = list(mul)
        for k in range(len(out)):
            out[k] = rem[k]
            rem[k + i] += rem[k]
        poly = out
    return poly


@functools.cache
def _mw_rec(m: int, n: int, u: int) -> int:
    if u < 0:
        return 0
    if m == 0 or n == 0:
        return 1 if u == 0 else 0
    return _mw_rec(m - 1, n, u - n) + _mw_rec(m, n - 1, u)


def mw_counts_s(m: int, n: int) -> list[int]:
    """Return the same frequencies by the recursion f(m, n, u) = f(m-1, n, u-n) + f(m, n-1, u)."""
    return [_mw_rec(m, n, u) for u in range(m * n + 1)]


def tie_sum(values: list[Fr]) -> int:
    """Sum (t^3 - t) over the groups of equal values."""
    counts: dict[Fr, int] = {}
    for v in values:
        counts[v] = counts.get(v, 0) + 1
    return sum(t**3 - t for t in counts.values())


def normal_p(z: mp.mpf, alt: int, route: str) -> mp.mpf:
    """Return the p-value of a normal deviate already shifted by the continuity rule.

    alt 0 two-sided (z = (|s - mu| - c) / sigma), 1 less (Phi(z)), 2 greater (1 - Phi(z)).
    """
    def sf(t: mp.mpf) -> mp.mpf:
        return mp.erfc(t / mp.sqrt(2)) / 2 if route == "O" else 1 - mp.ncdf(t)

    if alt == 0:
        return min(mp.mpf(1), 2 * sf(z))
    if alt == 1:
        return sf(-z)
    return sf(z)


def exact_p(counts: list[int], stat: int, alt: int) -> Fr:
    """p-value from the frequencies of a statistic symmetric about the middle."""
    total = sum(counts)
    le = Fr(sum(counts[: stat + 1]), total)
    ge = Fr(sum(counts[stat:]), total)
    if alt == 0:
        return min(Fr(1), 2 * min(le, ge))
    return le if alt == 1 else ge


def mann_whitney(x: list[Fr], y: list[Fr], opts: RankOpts,
                 route: str) -> tuple[Fr, mp.mpf, mp.mpf | None]:
    """(U of x, p-value, z or None). Route O ranks the pooled sample; route S counts the pairs."""
    alt, method, cont, digits = opts
    m, n = len(x), len(y)
    if route == "O":
        pooled = x + y
        ranks = rank_o(pooled, "average")
        u = sum(ranks[:m]) - Fr(m * (m + 1), 2)
    else:
        u = sum(Fr(1) if a > b else Fr(1, 2) if a == b else Fr(0) for a in x for b in y)
    ties = tie_sum(x + y)
    if method == 0:
        if ties or not binom_limit_ok(m, n, digits):
            raise InvalidError(METHOD_NAME)
        counts = mw_counts_o(m, n) if route == "O" else mw_counts_s(m, n)
        return u, mpf(exact_p(counts, int(u), alt)), None
    big_n = m + n
    var = Fr(m * n, 12) * (big_n + 1 - Fr(ties, big_n * (big_n - 1)))
    if var <= 0:
        raise NoValueError
    z = _z(u - Fr(m * n, 2), var, alt, cont)
    return u, normal_p(z, alt, route), z


def _z(dev: Fr, var: Fr, alt: int, cont: int) -> mp.mpf:
    c = Fr(1, 2) if cont else Fr(0)
    if alt == 0:
        num = abs(dev) - c
    elif alt == 1:
        num = dev + c
    else:
        num = dev - c
    return mpf(num) / mp.sqrt(mpf(var))


def wilcoxon(d: list[Fr], zero: int, opts: RankOpts,
             route: str) -> tuple[Fr, mp.mpf, mp.mpf | None]:
    """(T+, p-value, z or None) of the signed-rank test; zero 0 wilcox, 1 pratt, 2 zsplit."""
    alt, method, cont, digits = opts
    if zero == 0:
        d = [v for v in d if v != 0]
    n = len(d)
    if n == 0:
        raise NoValueError
    a = [abs(v) for v in d]
    ranks = rank_o(a, "average") if route == "O" else rank_s(a, "average")
    tplus = sum(r for r, v in zip(ranks, d, strict=True) if v > 0)
    n0 = sum(1 for v in d if v == 0)
    if zero == 2:
        tplus += sum(r for r, v in zip(ranks, d, strict=True) if v == 0) / 2
    if method == 0:
        nonzero = [v for v in a if v != 0]
        if n0 or tie_sum(nonzero) or n >= digits:
            raise InvalidError(METHOD_NAME)
        counts = _signed_counts(n, route)
        return tplus, mpf(exact_p(counts, int(tplus), alt)), None
    if zero == 1:
        mu = Fr(n * (n + 1) - n0 * (n0 + 1), 4)
        var = Fr(n * (n + 1) * (2 * n + 1) - n0 * (n0 + 1) * (2 * n0 + 1), 24)
        var -= Fr(tie_sum([v for v in a if v != 0]), 48)
    else:
        mu = Fr(n * (n + 1), 4)
        var = Fr(n * (n + 1) * (2 * n + 1), 24) - Fr(tie_sum(a), 48)
    if var <= 0:
        raise NoValueError
    z = _z(tplus - mu, var, alt, cont)
    return tplus, normal_p(z, alt, route), z


def _signed_counts(n: int, route: str) -> list[int]:
    """Return the frequencies of T+ = 0 .. n (n + 1) / 2.

    O: the product of (1 + q^i). S: brute force over the sign vectors for n <= 16, a
    dictionary of subset sums otherwise.
    """
    top = n * (n + 1) // 2
    if route == "O":
        c = [1] + [0] * top
        for i in range(1, n + 1):
            for k in range(top, i - 1, -1):
                c[k] += c[k - i]
        return c
    if n <= 16:
        c = [0] * (top + 1)
        for signs in itertools.product((0, 1), repeat=n):
            c[sum(i + 1 for i, s in enumerate(signs) if s)] += 1
        return c
    sums = {0: 1}
    for i in range(1, n + 1):
        nxt = dict(sums)
        for s, c in sums.items():
            nxt[s + i] = nxt.get(s + i, 0) + c
        sums = nxt
    return [sums.get(k, 0) for k in range(top + 1)]


def fisher(table: list[int], alt: int, route: str) -> tuple[mp.mpf | None, mp.mpf, mp.mpf]:
    """Return (odds ratio or None, p-value, sum of |ln Gamma|) of a table [a, b, c, d].

    Two-sided: the sum of P(t) over the tables with P(t) <= P(obs) (1 + 1e-7).
    """
    a, b, c, d = table
    r1, r2, c1 = a + b, c + d, a + c
    big_n = a + b + c + d
    lo, hi = max(0, c1 - r2), min(r1, c1)
    if route == "O":
        # Whole-number weights over the common denominator C(N, c1): exact and fast.
        den = math.comb(big_n, c1)
        num = {t: math.comb(r1, t) * math.comb(r2, c1 - t) for t in range(lo, hi + 1)}
        tol = FISHER_REL.denominator
        if alt == 1:
            top = sum(v for t, v in num.items() if t <= a)
        elif alt == 2:
            top = sum(v for t, v in num.items() if t >= a)
        else:
            top = sum(v for v in num.values() if v * tol <= num[a] * (tol + 1))
        p = min(mpf(Fr(top, den)), mp.mpf(1))
        odds = None if b * c == 0 else mpf(Fr(a * d, b * c))
        return odds, p, _lgamma_sum(table)

    g = mp.loggamma
    with mp.workdps(S_DPS):
        head = g(r1 + 1) + g(r2 + 1) + g(c1 + 1) + g(big_n - c1 + 1) - g(big_n + 1)
        probs = {t: mp.exp(head - g(t + 1) - g(r1 - t + 1) - g(c1 - t + 1)
                           - g(r2 - c1 + t + 1)) for t in range(lo, hi + 1)}
    obs = probs[a]
    if alt == 1:
        p = mp.fsum(v for t, v in probs.items() if t <= a)
    elif alt == 2:
        p = mp.fsum(v for t, v in probs.items() if t >= a)
    else:
        p = mp.fsum(v for v in probs.values() if v <= obs * (1 + mpf(FISHER_REL)))
    odds = None if b * c == 0 else mp.mpf(a) * d / (mp.mpf(b) * c)
    return odds, min(p, mp.mpf(1)), _lgamma_sum(table)


def _lgamma_sum(table: list[int]) -> mp.mpf:
    """Sum of |ln Gamma| of the nine factorials of the hypergeometric probability."""
    a, b, c, d = table
    terms = [a + b + 1, c + d + 1, a + c + 1, b + d + 1, a + b + c + d + 1,
             a + 1, b + 1, c + 1, d + 1]
    return mp.fsum(abs(mp.loggamma(t)) for t in terms)


# Section: correlation.


def pearson_o(x: list[Fr], y: list[Fr]) -> mp.mpf:
    """Sxy / sqrt(Sxx Syy) with exact sums."""
    mx, my = sum(x) / len(x), sum(y) / len(y)
    sxy = sum((a - mx) * (b - my) for a, b in zip(x, y, strict=True))
    sxx = sum((a - mx) ** 2 for a in x)
    syy = sum((b - my) ** 2 for b in y)
    if sxx == 0 or syy == 0:
        raise NoValueError
    return mpf(sxy) / mp.sqrt(mpf(sxx) * mpf(syy))


def pearson_s(x: list[Fr], y: list[Fr]) -> mp.mpf:
    """Return the raw-sum form (n Sxy' - Sx Sy) / sqrt(...) at 100 digits."""
    with mp.workdps(S_DPS):
        n = len(x)
        xs, ys = [mpf(v) for v in x], [mpf(v) for v in y]
        sx, sy = mp.fsum(xs), mp.fsum(ys)
        sxy = mp.fsum(a * b for a, b in zip(xs, ys, strict=True))
        sxx, syy = mp.fsum(a * a for a in xs), mp.fsum(b * b for b in ys)
        den = mp.sqrt((n * sxx - sx**2) * (n * syy - sy**2))
        if den == 0:
            raise NoValueError
        return (n * sxy - sx * sy) / den


def spearman(x: list[Fr], y: list[Fr], route: str) -> mp.mpf:
    """Pearson of the average ranks."""
    if route == "O":
        return pearson_o(rank_o(x, "average"), rank_o(y, "average"))
    return pearson_s(rank_s(x, "average"), rank_s(y, "average"))


def kendall(x: list[Fr], y: list[Fr], route: str) -> mp.mpf:
    """tau-b = (nc - nd) / sqrt((n0 - n1)(n0 - n2))."""
    n = len(x)
    n0 = n * (n - 1) // 2
    if route == "O":
        nc = nd = 0
        for i in range(n):
            for j in range(i + 1, n):
                s = (x[i] - x[j]) * (y[i] - y[j])
                nc += s > 0
                nd += s < 0
        diff = nc - nd
        n1 = sum(t * (t - 1) // 2 for t in _groups(x))
        n2 = sum(t * (t - 1) // 2 for t in _groups(y))
    else:
        def sign(v: Fr) -> int:
            return (v > 0) - (v < 0)
        pairs = list(itertools.combinations(range(n), 2))
        diff = sum(sign(x[i] - x[j]) * sign(y[i] - y[j]) for i, j in pairs)
        n1 = sum(1 for i, j in pairs if x[i] == x[j])
        n2 = sum(1 for i, j in pairs if y[i] == y[j])
    den = (n0 - n1) * (n0 - n2)
    if den == 0:
        raise NoValueError
    return mp.mpf(diff) / mp.sqrt(den)


def _groups(v: list[Fr]) -> list[int]:
    counts: dict[Fr, int] = {}
    for a in v:
        counts[a] = counts.get(a, 0) + 1
    return list(counts.values())
