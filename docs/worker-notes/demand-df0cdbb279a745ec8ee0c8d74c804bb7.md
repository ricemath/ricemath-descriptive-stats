start: read examples/validation_report.rs pattern, add entries for part-2 list, coverage test, specs, docs sentences.
step: read report code; next: add rows module by module (t_tests, quantile, moments first)
done: t_tests, weighted_quantile, weighted_variance rows in report. next: regression, correlation, kendall_merge
done: regression rows. next: correlation_tests, kendall_merge, p_adjust
done: correlation, kendall_merge. next: p_adjust, ecdf, censored, anova, autocorr, categorical, levene, kde
done: censored(mean,interval,logrank), kolmogorov_exact_sf. km quantile + other ecdf = NOT_IN_REPORT. next: kruskal, ljung_box, mcnemar/phi, levene, kde
done: kruskal, ljung, mcnemar, phi, levene. next: kde, then coverage test, spec, docs, regenerate report
done: kde, report regenerated, coverage test passes. next: README numbers + sentences, specs, gate
done: spec/p_adjust.yaml + check_specs. next: full gate
- 2026-12-25T14:28:35Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: CHANGELOG.md, README.md, docs/excel.md, docs/expansion/censored-data-rs.md, docs/expansion/two-sample-tests-rs.md, docs/matlab.md, docs/perl.md, docs/validation-report.json, docs/worker-notes/demand-df0cdbb279a745ec8ee0c8d74c804bb7.md, examples/validation_report.rs, python/README.md, spec/p_adjust.yaml.
