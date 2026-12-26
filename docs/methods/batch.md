# Methods: batch

## mean_batch

Calculates the mean of each row of a slice that holds `out.len()` rows of `row_len` values. Lane `i` is `moments::mean` of row `i`, with the same bits or the same error as the scalar call.

Steps: check `row_len > 0` and `data.len() == row_len * out.len()` (else `BatchError`, `out` not written); with feature `simd` use the wide kernel when it can run; otherwise run the scalar function on each row in chunks of at most 64 lanes. Nothing is allocated.

Source: a definition of applying the scalar function to each row; no equation of its own. The equation is that of `mean`.

## weighted_mean_batch

Calculates the weighted mean of each row of `data` with the same row of `weights`. Lane `i` is `moments::weighted_mean`. Steps and errors as `mean_batch`, with both slices checked.

Source: as `mean_batch`; the equation is that of `weighted_mean`.

## pearson_batch

Calculates the Pearson correlation of each row of `x` with the same row of `y`. Lane `i` is `correlation::pearson`. Steps and errors as `mean_batch`, with both slices checked.

Source: as `mean_batch`; the equation is that of `pearson`.
