Mutants not caught before this row: 2; killed by this row: 2; listed as equivalent: 0.

No mutant of this row is equivalent. Both are killed by a test in a `#[cfg(test)]` module:

| Location | Mutation | Test that kills it |
|---|---|---|
| src/support.rs `midpoint` | `<=` to `>` in the range check | `midpoint_of_tiny_values_keeps_the_last_bit`: the midpoint of two smallest subnormals must be the smallest subnormal; halving first gives 0. |
| src/wilcoxon.rs `cdf` | `>` to `>=` in the complement check | `cdf_at_the_middle_limit_sums_from_below`: with asymmetric counts and the limit at half the rank sum, the direct sum and the complement differ. |
