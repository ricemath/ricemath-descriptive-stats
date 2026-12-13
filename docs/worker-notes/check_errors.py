"""Worker script: show the real error class of each error case named on the Python page."""
import sys
sys.path.insert(0, "python")
import pyrmathstats as s

def t(f, *a):
    try:
        print(f.__name__, f(*a))
    except Exception as e:
        print(f.__name__, type(e).__name__, getattr(e, "reason", e))

t(s.skewness, [1.0, 1.0, 1.0], 1)
t(s.pearson, [1.0, 1.0, 1.0], [1.0, 2.0, 3.0])
t(s.pearson, [1.0, 2.0], [1.0, 2.0, 3.0])
t(s.mean, [])
t(s.mad, [1.0, 2.0, 3.0], [0.0])
t(s.fisher_exact, [[1, 2, 3]], 0)
t(s.fisher_odds_ratio_interval, [[1, 9], [11, 3]], 1.5, 0)
t(s.weighted_mean, [1.0, 2.0], [1.0, -1.0])
t(s.mann_whitney, [1.0, 2.0], [2.0, 3.0], 0, 0, 0, [0.0] * 30)
t(s.quantile_sorted, [2.0, 1.0], 0.5, 6)
t(s.rank, [1.0, 2.0], 7, [0] * 2, [0.0] * 2)
t(s.mean, [1e308, 1e308])
t(s.wilcoxon, [0.0, 0.0], 0, 0, 1, 0, [0.0] * 10)
t(s.iqr, [1.0, 1.0], 6)
t(s.weighted_variance_reliability, [1.0, 2.0], [1.0, 0.0])
