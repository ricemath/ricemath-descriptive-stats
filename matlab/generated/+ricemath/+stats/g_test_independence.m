function varargout = g_test_independence(counts, rows, cols)
% G_TEST_INDEPENDENCE G test of independence of a row-major table.
%   result = ricemath.stats.g_test_independence(counts, rows, cols)
% Inputs:
%   counts: integer vector, non-negative; uint64 keeps exact counts.
%   rows: integer code; an array broadcasts and keeps its shape.
%   cols: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, df, p_value, min_expected; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p_value', 'min_expected'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('g_test_independence', fields, ...
                                 {counts}, rows, cols);
end
