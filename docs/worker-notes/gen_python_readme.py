"""Worker script: build python/README.md; every printed result comes from a real run."""
import re, sys, io, contextlib
sys.path.insert(0, "tools"); sys.path.insert(0, "python")
import check_pages as cp
import pyrmathstats as stats
B = cp.BASE
fn = open("docs/pages/functions.md", encoding="utf-8").read()
secs = cp.sections(fn)
def plain(n): return cp.plain(secs[cp.normalize(n)][0])
def method(n):
    m = re.search(r"\*\*Method:\*\*\s*(.*)", secs[cp.normalize(n)][0]); return m[1].strip()
ALIAS = {"S": "Sequence[float]", "R": "TestResult", "I": "Interval", "T": "Sequence[Sequence[int]]"}
sigs = {}
pyi = open("python/pyrmathstats/__init__.pyi").read()
for m in re.finditer(r"^def (\w+)\((.*?)\) -> ([\w\[\]]+): \.\.\.", pyi, re.M | re.S):
    if m[1].endswith("_f32"): continue
    args = ", ".join(a.strip() for a in m[2].replace("\n", " ").split(",") if a.strip())
    args = re.sub(r": (S|R|I|T)\b", lambda x: ": " + ALIAS[x[1]], args)
    sigs[m[1]] = f"{m[1]}({args}) -> {ALIAS.get(m[3], m[3])}"
assert len(sigs) == 36
U = "same as the data"; NU = "none"
def D(n="data", extra="", mn="at least one"): return (n, "Sequence[float]", U, "The values to describe." if n == "data" else "The values, sorted from smallest to largest.", f"{mn} finite value{extra}; fewer than 2^53 values")
def W(): return ("weights", "Sequence[float]", NU, "One weight for each data value. A bigger weight gives that value more influence.", "Same length as `data`; each weight finite and not negative; the sum is more than 0")
def P(): return ("p", "float", NU, "The fraction of the data that lies below the answer. 0.5 gives the median.", "Finite, from 0 to 1")
def K(): return ("kind", "int", NU, "The quantile rule, as a code: 0 is Hyndman-Fan type 1 and 8 is type 9.", "Integer from 0 to 8")
def BI(): return ("bias", "int (`Bias`)", NU, "`Bias.BIASED` (0) describes the data you give. `Bias.CORRECTED` (1) adjusts for a sample taken from a larger population.", "0 or 1")
def AL(): return ("alternative", "int (`Alternative`)", NU, "The direction to test: `Alternative.TWO_SIDED` (0), `Alternative.LESS` (1) or `Alternative.GREATER` (2).", "0, 1 or 2")
def SC(t): return ("scratch", "Sequence[float]", NU, "Work space. The function copies it and never shows it to you. The values in it do not matter.", t)
def XY(mn="two"): return [("x", "Sequence[float]", "own unit of x", "The first measurements.", f"Finite; at least {mn} values; same length as `y`"), ("y", "Sequence[float]", "own unit of y", "The paired measurements, in the same order as `x`.", "Finite; same length as `x`")]
def XY2(): return [("x", "Sequence[float]", U, "The first sample.", "At least one finite value"), ("y", "Sequence[float]", U, "The second sample.", "At least one finite value")]
def TB(): return ("table", "Sequence[Sequence[int]]", "counts", "A table with two rows of two counts: `[[a, b], [c, d]]`.", "Four integers; each from 0 to 2^64 - 1; the total is below 2^53")
CONT = ("continuity", "int", NU, "1 applies the half-step correction to the normal approximation. 0 omits it. The exact method ignores it.", "0 or 1")
METH = ("method", "int (`Method`)", NU, "`Method.EXACT` (0) counts the possible rank outcomes. `Method.ASYMPTOTIC` (1) uses a normal approximation.", "0 or 1")
dataset = "[4.0, 1.0, 3.0, 2.0, 10.0]"
E_DATA = ("InvalidInputError", "ValueError", "A data list is empty, is too long, or holds NaN or an infinite value.", "Remove or replace the bad values.")
def E_SC(): return ("InvalidInputError", "ValueError", "`scratch` is shorter than the limit in the table.", "Pass a longer list, for example `[0.0] * 100`.")
def E_NV(c): return ("NoValueError", "ArithmeticError", c, "Check the data. The input is valid, but the answer has no finite value.")
E_P = ("InvalidInputError", "ValueError", "`p` is not a finite number from 0 to 1.", "Pass `p` in the range 0 to 1.")
E_K = ("InvalidInputError", "ValueError", "`kind` is not from 0 to 8.", "Pass a code from 0 to 8.")
E_W = ("InvalidInputError", "ValueError", "A weight is negative or not finite, the lengths differ, or the weights add up to 0.", "Correct the weights.")
E_TB = ("InvalidInputError", "ValueError", "The table total is too large.", "Use a table with a smaller total.")
E_TB2 = ("ValueError", "ValueError", "The table does not have two rows of two integer counts in the range 0 to 2^64 - 1. Python checks this before the library runs.", "Pass `[[a, b], [c, d]]` with integer counts.")
E_PAIR = ("InvalidInputError", "ValueError", "`x` and `y` have different lengths, or are too short.", "Pass paired lists of the same length.")
def E_CONST(): return E_NV("`x` or `y` has the same value everywhere, so the coefficient has no value.")
RF = "A `float` in the unit of the data."
G = {}
def add(n, inputs, result, errors, ex): G[n] = (inputs, result, errors, ex)
def mk(body): return f"import pyrmathstats as stats\n\n{body}"
x8 = "[1.1, 2.3, 3.2, 4.8]"; y8 = "[0.9, 2.0, 3.9, 4.4, 6.0]"
xp = "[1.1, 2.3, 3.2, 4.8, 5.0]"
add("sort_values", [D(mn="zero or more")], "A new `list[float]` with the values from smallest to largest. Your list does not change.", [E_DATA], mk("print(stats.sort_values([3.0, 1.0, 2.0]))"))
add("median", [D()], RF, [E_DATA], mk("print(stats.median([7.0, 1.0, 3.0, 100.0]))"))
add("rank", [D(), ("method", "int", NU, "How equal values share rank: 0 average, 1 minimum, 2 maximum, 3 dense, 4 ordinal (ties by input position).", "Integer from 0 to 4"), ("order", "Sequence[int]", NU, "Work space for the sorted positions. Its values do not matter.", "At least as long as `data`"), ("out", "Sequence[float]", NU, "Work space with the length of the result. Its values do not matter.", "At least as long as `data`")], "A new `list[float]` of ranks, in the order of `data`. The first rank is 1. Your lists do not change.", [E_DATA, ("InvalidInputError", "ValueError", "`order` or `out` is too short, or `method` is not from 0 to 4.", "Pass longer lists, for example `[0] * len(data)` and `[0.0] * len(data)`.")], mk("data = [10.0, 20.0, 20.0, 30.0]\nprint(stats.rank(data, 0, [0] * len(data), [0.0] * len(data)))"))
add("quantile", [D(), P(), K()], RF, [E_DATA, E_P, E_K], mk(f"print(stats.quantile({dataset}, 0.5, 6))"))
add("quantile_sorted", [D("sorted"), P(), K()], RF, [E_DATA, E_P, E_K, ("InvalidInputError", "ValueError", "`sorted` is not in increasing order.", "Sort the values first, for example with `sort_values`.")], mk("print(stats.quantile_sorted([1.0, 2.0, 3.0, 4.0, 10.0], 0.25, 6))"))
add("iqr", [D(), K()], RF, [E_DATA, E_K, E_NV("The result is not finite.")], mk(f"print(stats.iqr({dataset}, 6))"))
wd = "data = [1.0, 2.0, 3.0, 4.0]\nweights = [1.0, 1.0, 2.0, 2.0]\n"
add("weighted_quantile", [D(), W(), P()], "A `float`: one of the data values. A value with weight 0 is never chosen.", [E_DATA, E_W, E_P], mk(wd + "print(stats.weighted_quantile(data, weights, 0.5))"))
add("weighted_quantile_sorted", [D("sorted"), W(), P()], "A `float`: one of the data values. A value with weight 0 is never chosen.", [E_DATA, E_W, E_P, ("InvalidInputError", "ValueError", "`sorted` is not in increasing order.", "Sort the values and their weights together first.")], mk(wd.replace("data", "sorted") + "print(stats.weighted_quantile_sorted(sorted, weights, 0.5))"))
add("weighted_median", [D(), W()], "A `float`: one of the data values. A value with weight 0 is never chosen.", [E_DATA, E_W], mk(wd + "print(stats.weighted_median(data, weights))"))
add("mean", [D()], RF, [E_DATA, E_NV("The result is not finite, for example because the sum is too large.")], mk(f"print(stats.mean({dataset}))"))
add("variance", [D(extra=" (at least 2 with `Bias.CORRECTED`)"), BI()], "A `float` in the unit of the data, squared. Equal values give 0.", [E_DATA, E_NV("The result is not finite.")], mk(f"print(stats.variance({dataset}, stats.Bias.CORRECTED))"))
add("skewness", [D(extra=" (at least 3 with `Bias.CORRECTED`)"), BI()], "A `float` without a unit. A positive value means a longer tail on the high side.", [E_DATA, E_NV("The data have no spread (all values equal), or the result is not finite.")], mk(f"print(stats.skewness({dataset}, stats.Bias.CORRECTED))"))
add("kurtosis", [D(extra=" (at least 4 with `Bias.CORRECTED`)"), BI()], "A `float` without a unit: the excess kurtosis. A normal distribution has the value 0.", [E_DATA, E_NV("The data have no spread (all values equal), or the result is not finite.")], mk(f"print(stats.kurtosis({dataset}, stats.Bias.CORRECTED))"))
add("weighted_mean", [D(), W()], RF, [E_DATA, E_W, E_NV("The result is not finite.")], mk(wd + "print(stats.weighted_mean(data, weights))"))
WV = "A `float` in the unit of the data, squared."
add("weighted_variance", [D(), W()], WV, [E_DATA, E_W, E_NV("The result is not finite.")], mk(wd + "print(stats.weighted_variance(data, weights))"))
add("weighted_variance_frequency", [D(), W()], WV, [E_DATA, E_W, E_NV("The result is not finite, or the weights add up to 1 or less.")], mk(wd + "print(stats.weighted_variance_frequency(data, weights))"))
add("weighted_variance_reliability", [D(), W()], WV, [E_DATA, E_W, E_NV("The result is not finite, for example when only one weight is more than 0.")], mk(wd + "print(stats.weighted_variance_reliability(data, weights))"))
PR = ("proportion", "float", NU, "The fraction of values to cut from each end.", "Finite; at least 0 and below 0.5")
EPR = ("InvalidInputError", "ValueError", "`proportion` is outside its limits.", "Pass a number from 0 up to, but not including, 0.5.")
add("trimmed_mean", [D(), PR], RF, [E_DATA, EPR, E_NV("The result is not finite.")], mk(f"print(stats.trimmed_mean({dataset}, 0.2))"))
add("winsorized_mean", [D(), PR], RF, [E_DATA, EPR, E_NV("The result is not finite.")], mk(f"print(stats.winsorized_mean({dataset}, 0.2))"))
add("hodges_lehmann", [D(), SC("At least n * (n + 1) / 2 values, where n is the length of `data`")], RF, [E_DATA, E_SC()], mk(f"data = {dataset}\nprint(stats.hodges_lehmann(data, [0.0] * 15))"))
add("hodges_lehmann_shift", XY2() + [SC("At least len(x) * len(y) values")], "A `float` in the unit of the data: the typical difference x minus y. A positive value puts `x` above `y`.", [E_DATA, E_SC(), E_NV("A difference is not finite.")], mk(f"x = {x8}\ny = {y8}\nprint(stats.hodges_lehmann_shift(x, y, [0.0] * 20))"))
SP = "A `float` in the unit of the data. It is never negative."
add("mad", [D(), SC("At least n values")], SP, [E_DATA, E_SC(), E_NV("The result is not finite.")], mk(f"data = {dataset}\nprint(stats.mad(data, [0.0] * 5))"))
add("mad_normal", [D(), SC("At least n values")], SP, [E_DATA, E_SC(), E_NV("The result is not finite.")], mk(f"data = {dataset}\nprint(stats.mad_normal(data, [0.0] * 5))"))
add("sn", [D(mn="at least two"), SC("At least 2 * n values")], SP + " The function makes no small-sample correction.", [E_DATA, E_SC(), E_NV("The result is not finite.")], mk(f"data = {dataset}\nprint(stats.sn(data, [0.0] * 10))"))
add("qn", [D(mn="at least two"), SC("At least n * (n - 1) / 2 values")], SP + " The function makes no small-sample correction.", [E_DATA, E_SC(), E_NV("The result is not finite.")], mk(f"data = {dataset}\nprint(stats.qn(data, [0.0] * 10))"))
add("mann_whitney", XY2() + [AL(), METH, CONT, SC("At least len(x) + len(y) values. The exact method also needs about len(x) * len(y) / 2 + 1")], "A `TestResult`. `statistic` is the U value of `x`, without a unit. `p_value` is from 0 to 1.", [E_DATA, E_SC(), ("InvalidInputError", "ValueError", "The exact method gets tied values or samples that are too large.", "Use `Method.ASYMPTOTIC`."), E_NV("The normal approximation has a rank variance of 0.")], mk(f"x = {x8}\ny = {y8}\nresult = stats.mann_whitney(x, y, stats.Alternative.TWO_SIDED, stats.Method.EXACT, 0, [0.0] * 30)\nprint(result)"))
add("wilcoxon", [D(), ("zero", "int", NU, "How to treat a difference of 0: 0 drops it, 1 ranks it and then omits it (Pratt), 2 shares its rank between both signs.", "0, 1 or 2"), AL(), METH, CONT, SC("At least n values. The exact method also needs about n * (n + 1) / 4 + 1")], "A `TestResult`. `statistic` is the sum of the ranks of the positive differences, without a unit. `p_value` is from 0 to 1.", [E_DATA, E_SC(), ("InvalidInputError", "ValueError", "The exact method gets zero differences that it must rank, tied absolute differences, or too many values.", "Use `Method.ASYMPTOTIC`."), E_NV("All differences are 0 with `zero=0`, or the variance is 0.")], mk("differences = [1.5, -0.4, 2.2, 3.1, -1.2, 0.7]\nresult = stats.wilcoxon(differences, 0, stats.Alternative.TWO_SIDED, stats.Method.EXACT, 0, [0.0] * 40)\nprint(result)"))
TBL = "table = [[1, 9], [11, 3]]\n"
add("fisher_exact", [TB(), AL()], "A `TestResult`. `statistic` is the sample odds ratio, without a unit. It can be `inf` or `nan`. `p_value` is from 0 to 1.", [E_TB2, E_TB], mk(TBL + "print(stats.fisher_exact(table, stats.Alternative.TWO_SIDED))"))
add("fisher_conditional_odds_ratio", [TB()], "A `float` without a unit. It can be 0, `inf` or `nan`.", [E_TB2, E_TB], mk(TBL + "print(stats.fisher_conditional_odds_ratio(table))"))
add("fisher_odds_ratio_interval", [TB(), ("confidence", "float", NU, "The confidence level, for example 0.95.", "Finite, above 0 and below 1"), AL()], "An `Interval` with the fields `lower` and `upper`, without a unit. `upper` can be `inf`.", [E_TB2, E_TB, ("InvalidInputError", "ValueError", "`confidence` is not above 0 and below 1.", "Pass a level such as 0.95.")], mk(TBL + "print(stats.fisher_odds_ratio_interval(table, 0.95, stats.Alternative.TWO_SIDED))"))
CO = "A `float` from -1 to 1, without a unit. A positive value means that the pairs rise together."
xy = f"x = {xp}\ny = {y8}\n"
add("pearson", XY(), CO, [E_DATA, E_PAIR, E_CONST()], mk(xy + "print(stats.pearson(x, y))"))
add("spearman", XY() + [SC("At least 3 * n values")], CO, [E_DATA, E_PAIR, E_SC(), E_CONST()], mk(xy + "print(stats.spearman(x, y, [0.0] * 15))"))
add("kendall_tau_b", XY(), CO, [E_DATA, E_PAIR, E_CONST()], mk(xy + "print(stats.kendall_tau_b(x, y))"))
add("kendall_tau_b_merge", XY() + [SC("At least 3 * n values")], CO, [E_DATA, E_PAIR, E_SC(), E_CONST()], mk(xy + "print(stats.kendall_tau_b_merge(x, y, [0.0] * 15))"))
add("pearson_test", XY("three") + [AL()], "A `TestResult`. `statistic` is the coefficient, from -1 to 1. `p_value` is from 0 to 1.", [E_DATA, E_PAIR, E_CONST()], mk(xy + "print(stats.pearson_test(x, y, stats.Alternative.TWO_SIDED))"))
add("spearman_test", XY("three") + [AL(), SC("At least 3 * n values")], "A `TestResult`. `statistic` is the coefficient, from -1 to 1. `p_value` is from 0 to 1.", [E_DATA, E_PAIR, E_SC(), E_CONST()], mk(xy + "print(stats.spearman_test(x, y, stats.Alternative.TWO_SIDED, [0.0] * 15))"))
assert set(G) == set(sigs), set(sigs) ^ set(G)

def run(code):
    out = io.StringIO(); ns = {}
    with contextlib.redirect_stdout(out): exec(code, ns)
    return out.getvalue()
ORDER = ["sort_values","median","rank","quantile","quantile_sorted","iqr","weighted_quantile","weighted_quantile_sorted","weighted_median","mean","variance","skewness","kurtosis","weighted_mean","weighted_variance","weighted_variance_frequency","weighted_variance_reliability","trimmed_mean","winsorized_mean","hodges_lehmann","hodges_lehmann_shift","mad","mad_normal","sn","qn","mann_whitney","wilcoxon","fisher_exact","fisher_conditional_odds_ratio","fisher_odds_ratio_interval","pearson","spearman","kendall_tau_b","kendall_tau_b_merge","pearson_test","spearman_test"]
assert sorted(ORDER) == sorted(G)
GROUPS = [("Order and ranks", ORDER[0:3]), ("Quantiles and middle spread", ORDER[3:9]), ("Means and moments", ORDER[9:17]), ("Typical values with less influence from extremes", ORDER[17:21]), ("Spread with less influence from extremes", ORDER[21:25]), ("Compare groups and paired changes", ORDER[25:27]), ("Tables of counts and odds", ORDER[27:30]), ("Association between paired measurements", ORDER[30:36])]

def section(n):
    inputs, result, errors, ex = G[n]
    L = [f"### `{n}`", "", f"**In plain words:** {plain(n)}", "", f"- **Call:** `{sigs[n]}`. The `{n}_f32` form takes the same arguments and rounds the inputs to 32-bit floats first."]
    L += ["- **Inputs:**", "", "  | Name | Type | Unit | Meaning | Limits |", "  | --- | --- | --- | --- | --- |"]
    L += [f"  | `{a}` | `{b}` | {c} | {d} | {e}. |" for a, b, c, d, e in inputs]
    L += ["", f"- **Result:** {result}", "- **Errors:**"]
    L += [f"  - `{c}` (also a `{b}`): {w} {f}" for c, b, w, f in errors]
    L += ["", "- **Example:**", "", "```python", ex.rstrip(), "```", "", "The program prints:", "", "```text", run(ex).rstrip("\n"), "```", "", f"- **Method:** {method(n)}", ""]
    return "\n".join(L)

intro = fn.split("## In plain words")[1].split("## Words to know")[0].strip()
QS1 = '''import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
print(f"mean: {stats.mean(data)}")
print(f"quantile: {stats.quantile(data, 0.75, 6)}")
print(f"mad: {stats.mad(data, [0.0] * len(data))}")
result = stats.fisher_exact([[1, 9], [11, 3]], stats.Alternative.TWO_SIDED)
print(f"fisher p_value: {result.p_value:.6g}")'''
QS2 = '''import pyrmathstats as stats

data = [4.0, 1.0, 3.0, 2.0]
try:
    stats.quantile(data, 0.75, 9)
except stats.InvalidInputError as error:
    print(f"error in argument {error.name}: {error.reason}")'''
ERR = '''import pyrmathstats as stats

try:
    stats.mean([1.0, float("nan")])
except stats.InvalidInputError as error:
    print(type(error).__name__, error.kind_name)
    print("argument:", error.name)
    print("reason:", error.reason)
    print("status:", error.status)
    print("position:", error.position)
    print("is a ValueError:", isinstance(error, ValueError))'''
def blk(code): return f"```python\n{code}\n```\n\nThe program prints:\n\n```text\n{run(code).rstrip(chr(10))}\n```\n"
index = "\n".join(f"- **{g}:** " + ", ".join(f"[`{n}`](#{n})" for n in ns) + "." for g, ns in GROUPS)
cl = open("CHANGELOG.md").read()
py_notes = re.search(r"## Python 0\.1\.1.*?(?=\n## |\Z)", cl, re.S)[0].strip().replace("## Python", "### Python")
head = f"""# pyrmathstats

{cp.LANGUAGES}

{intro}

`pyrmathstats` brings this library to Python. You do not need to know Rust to use it.

## Install

```sh
pip install pyrmathstats
```

- Python 3.11 or later is required.
- The package is one wheel (a ready-made package file) for each platform: Linux (x86_64 and aarch64), macOS (x86_64 and aarch64) and Windows (x64).
- The package needs no other package.

Import the package in your program:

```python
import pyrmathstats as stats
```

The [install guide]({B}docs/python-install.md) has more detail. The [wheel notes]({B}docs/python-wheels.md) and the [notes for Python users]({B}docs/python-notes.md) answer common questions. The [Python guide]({B}docs/python.md) describes how the package works inside.

## Quick start

This program gets four results. It prints a mean, a quantile, a median absolute deviation and a Fisher exact test p-value.

{blk(QS1)}
This program shows an error. The quantile code 9 is not valid, so the call raises `InvalidInputError`.

{blk(QS2)}
## Functions

Every function takes lists (or other sequences) of numbers. Each function copies its inputs and never changes them. Each function has an `_f32` form that rounds its inputs to 32-bit floats.

Option codes are whole numbers. `Alternative`, `Bias` and `Method` are `IntEnum` classes, so you can pass `Alternative.LESS` or the number 1.

- `Alternative`: `TWO_SIDED` (0) tests both directions, `LESS` (1) tests for a lower first sample or a negative link, `GREATER` (2) tests for a higher first sample or a positive link.
- `Bias`: `BIASED` (0) describes the data you give. `CORRECTED` (1) adjusts for a sample from a larger population.
- `Method`: `EXACT` (0) counts the possible outcomes. `ASYMPTOTIC` (1) uses a normal approximation.

Two classes hold results. `TestResult` has the fields `statistic` and `p_value`. `Interval` has the fields `lower` and `upper`. Both are frozen dataclasses.

Index of functions:

{index}

"""
out = head
for g, ns in GROUPS:
    out += "\n".join(section(n) for n in ns) + "\n"
out += f"""## Errors

A failed call raises a subclass of `StatsError`. Each class is also a built-in class, so `except ValueError` works too.

- `InvalidInputError` (also a `ValueError`): an input or an option is not valid.
- `NoValueError` (also an `ArithmeticError`): the input is valid, but the answer has no value.
- `NullPointerError` (also a `ValueError`): a required pointer is null.
- `PanicError` (also an `ArithmeticError`): the library caught an internal failure.
- `UnknownError` (also an `ArithmeticError`): the error kind is not known.

`LibraryNotFoundError` is raised at import time when the native library is missing.

An error has the attributes `status`, `kind`, `kind_name`, `name` (the argument), `reason` and `position`. Some errors also have `expected`, `found`, `index`, `expected_value` and `found_value`.

{blk(ERR)}
A table argument of the Fisher functions that has the wrong shape raises the built-in `ValueError`.

## Number types

- Data values are Python `float`. Every number result is a Python `float`.
- A Fisher table holds integers from 0 to 2^64 - 1.
- Option codes are `int`. The `IntEnum` classes `Alternative`, `Bias` and `Method` are accepted.
- A function that sorts or ranks returns a new `list[float]`.

## Accuracy

The validation report covers 25 functions, each with 64-bit and 32-bit floats.
The reference values are exact fractions or 60-digit high-precision values. A second calculation checks them.
The report measures each error in units of `eps * scale`. Here `eps` is the smallest step of the float type and `scale` is the size of the numbers in the test.
The largest error is 1.12 for 64-bit floats and 0.844 for 32-bit floats.
Read the [validation report]({B}docs/validation-report.json) for all numbers.

## Release notes

{py_notes}

The [full change log]({B}CHANGELOG.md) lists every release of every language.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-descriptive-stats/issues).

Not in this language: abs, erfc, exp, floor, from_f64, from_number, is_finite, is_nan, ln, ln_gamma, max, min, mul_add, number, sqrt, to_f64, total_cmp.

{cp.FOOTER}
"""
open("python/README.md", "w", encoding="utf-8").write(out)
print(len(out))
