/* C name, Excel id, argument shape, function help and output units. */
UDF(pearson_test, PEARSON_TEST, XYA, "Pearson correlation and its Student-t p-value for x and y. One row: statistic (unitless, -1 to 1), p_value (unitless). alternative: 0 two-sided, 1 less, 2 greater.")
UDF(spearman_test, SPEARMAN_TEST, XYAS, "Spearman rank correlation and its asymptotic p-value for x and y. One row: statistic (unitless, -1 to 1), p_value (unitless). alternative: 0 two-sided, 1 less, 2 greater; scratch: at least 3 times the length of x cells.")
UDF(pearson, PEARSON, XY, "Pearson correlation of x and y. Unitless, -1 to 1.")
UDF(spearman, SPEARMAN, XYS, "Spearman rank correlation of x and y. Unitless, -1 to 1. scratch: at least 3 times the length of x cells.")
