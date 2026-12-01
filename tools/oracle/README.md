# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the versions of the fixture
header). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the definitions in exact rational arithmetic, mpmath at 60 digits for a root or an error function, exact integer null distributions) and route S (selection by counting, plotting positions, raw power sums at 100 digits, pair counting, recursions and brute force, log-gamma sums), and the normal consistency constants by two routes. |
| `gen_fixtures.py` | The samples, the calls, the input error rows, route X (numpy and scipy in float64), the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv`, `samples.tsv`, `src/generated/consts.rs` and `MANIFEST`. It stops when routes O and S differ or when a row cannot be computed. |

Run from the repository root (about 11 seconds with 8 processes):

```
nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.
