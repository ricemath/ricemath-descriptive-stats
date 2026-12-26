# Methods: p_adjust

## p_adjust

Writes adjusted p-values in input order. Steps: check every `p` in `[0, 1]`; stable sort of the positions in `work`; then by `AdjustMethod`: Bonferroni and Sidak scale each value; Holm and Holm-Sidak take running maxima from the smallest p (step-down); Hochberg and the Benjamini-Hochberg and Benjamini-Yekutieli rules take running minima from the largest p (step-up). Every result is cut at 1; equal p-values get equal results. The formulas run in `f64`. Source: the named procedures are published; no text was read, so the function stays in the gap list.

## reject

Applies the step rule of the method at level `alpha` to the sorted p-values (`p_(1) <= ... <= p_(m)`) and writes flags in input order; returns the number rejected. Bonferroni: `p_(k) <= alpha / m`. Sidak: `p_(k) <= 1 - (1 - alpha)^(1/m)`. Holm: reject while `p_(k) <= alpha / (m + 1 - k)`. Hochberg: reject `1..k` for the largest `k` with that bound. Benjamini-Hochberg: largest `k` with `p_(k) <= k alpha / m`; Benjamini-Yekutieli divides by `c(m) = sum 1/i`. No source text was read; the function stays in the gap list.
