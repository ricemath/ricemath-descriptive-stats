# pyrmstats

Python package of the Rust statistics library ricemath-stats. It calls the C library of the
repository through `ctypes`; the platform wheel holds that library in `pyrmstats/_lib/`.

```sh
pip install pyrmstats
```

```python
import pyrmstats as stats

print(stats.mean([1.0, 2.0, 4.0]))
```

Documentation: https://github.com/ricemath/ricemath-stats-rust/blob/HEAD/docs/python.md
