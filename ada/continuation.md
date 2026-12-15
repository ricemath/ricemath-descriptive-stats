# Location and quantile continuation

This row adds exact product splitting and the three original location estimators.
The location fixtures and Rust property tests run in both precisions through Check_Helpers.
The 400-line limit leaves these requirements for the dependent continuation:

- Port Hodges_Lehmann_Shift and replay tests/data/hl_shift{,_f32}.tsv.
- Port Quantile, Quantile_Sorted and Iqr with the shared Floor_Product helper.
- Port Weighted_Quantile, Weighted_Quantile_Sorted and Weighted_Median.
- Replay all quantile fixtures in both precisions and port their Rust properties.
- Preserve input error order, error text, mutation rules and fixture bounds.

No fixture, generator, task plan or gate configuration changed.
