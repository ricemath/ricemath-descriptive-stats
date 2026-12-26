# First steps with pyrmathstats

pyrmathstats gives descriptive statistics, robust scale estimates and rank correlations for Python. Each function takes a list of numbers. The units are yours. A mean has your unit U. A variance has U squared.

Install the package first. Run this cell once.

```python
%pip install -q pyrmathstats==0.1.2
```

Import the package. Use the short name `ps` in the rest of this notebook.

```python
import pyrmathstats as ps
print("imported", ps.mean.__name__)
```

## The mean and the variance

Use `mean` for the arithmetic mean. The sample has eight values. Its mean is 5 U.

```python
data = [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]
average = ps.mean(data)
print("mean", average, "U")
```

Use `Bias.BIASED` to divide by n. Use `Bias.CORRECTED` to divide by n - 1. The biased variance is 4 U squared. The corrected variance is 32/7 U squared, about 4.571 U squared.

```python
population = ps.variance(data, ps.Bias.BIASED)
sample_variance = ps.variance(data, ps.Bias.CORRECTED)
print("variance", population, "biased;", sample_variance, "corrected")
```

A weighted mean uses one weight for each value. Equal weights give the plain mean.

```python
weighted = ps.weighted_mean(data, [1.0] * len(data))
print("weighted mean", weighted, "U")
```

## Robust spread with an outlier

The median absolute deviation (MAD) is the median of the distances to the median. One large value does not move it much. The sample below has one value of 100 U.

```python
base = [1.0, 2.0, 3.0, 4.0, 100.0]
scratch = [0.0] * 16
raw_mad = ps.mad(list(base), scratch)
sn_scale = ps.sn(list(base), scratch)
qn_scale = ps.qn(list(base), scratch)
print("MAD", raw_mad, "U; Sn", sn_scale, "U; Qn", qn_scale, "U")
```

The median is 3 U. The distances are 2, 1, 0, 1 and 97 U. The raw MAD is therefore 1 U.

## Rank and linear correlation

Pearson r measures a straight-line relation. Spearman rho and Kendall tau-b measure a monotonic relation. The data below is monotonic but not linear.

```python
x = [1.0, 2.0, 3.0, 4.0, 5.0]
y = [1.0, 4.0, 9.0, 16.0, 25.0]
rank_scratch = [0.0] * 15
r = ps.pearson(x, y)
rho = ps.spearman(x, y, rank_scratch)
tau = ps.kendall_tau_b(x, y)
print("Pearson r", r, "; Spearman rho", rho, "; Kendall tau-b", tau)
```

Rho and tau are 1 because the order is the same. Pearson r is below 1 because the points are not on a line.

## An error and how to read it

A wrong input raises an exception. The type name tells you the kind of error. The message names the input.

```python
try:
    ps.mean([])
except Exception as error:
    print(type(error).__name__, error)
```

## A table of values

A loop makes a small table. Each row is the mean of the whole numbers from 1 to n.

```python
for n in range(1, 6):
    print(n, ps.mean([float(k) for k in range(1, n + 1)]))
```

## Exercise

Compute the mean of the whole numbers from 1 to 10. The answer is 5.5 U. Try it before you run the next cell.

```python
exercise_answer = ps.mean([float(k) for k in range(1, 11)])
print("answer", exercise_answer, "U")
```

## Optional picture

A picture needs matplotlib. The cell below draws nothing when matplotlib is absent.

```python
try:
    import matplotlib
    print("matplotlib is available")
except ImportError:
    print("matplotlib is not available; no picture")
```

## Where to read more

The guide pages are [mean and variance](../docs/guide/mean-variance-and-moments.md), [MAD, Sn and Qn](../docs/guide/median-absolute-deviation-sn-qn.md) and [correlations](../docs/guide/pearson-spearman-kendall-correlations.md). The function index is in the [README](../README.md). The Python source is in [python/pyrmathstats](../python/pyrmathstats).
