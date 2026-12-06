% Typical calls of several modules on small samples; the numbers are for demonstration only.
% Copyright (c) 2026 Kevin J. Rice
x = [2.5 3.1 4.7 5.0 6.2 7.8 9.4];
y = [1.9 3.5 4.1 6.6 6.9 8.8 9.0];
fprintf('mean: %.12g\n', ricemath.stats.mean(x));
fprintf('median: %.12g\n', ricemath.stats.median(x));
fprintf('quantile: %.12g\n', ricemath.stats.quantile(x, 0.9, 6));
fprintf('pearson single: %.12g\n', ricemath.stats.pearson(single(x), single(y)));
r = ricemath.stats.mann_whitney(x, y, 0, 0, 0);
fprintf('mann-whitney: %.12g %.12g\n', r.statistic, r.p_value);
[value, err] = ricemath.stats.quantile(x, 0.5, 9);
fprintf('error: %s (%s), empty=%d\n', err.kind_name, err.field, isempty(value));
