function varargout = chi_square_independence(counts, rows, cols, yates)
% CHI_SQUARE_INDEPENDENCE Chi-square test of independence of a row-major table, with an optional Yates correction (0
%   or 1).
%   result = ricemath.stats.chi_square_independence(counts, rows, cols, yates)
% Inputs:
%   counts: integer vector, non-negative; uint64 keeps exact counts.
%   rows: integer code; an array broadcasts and keeps its shape.
%   cols: integer code; an array broadcasts and keeps its shape.
%   yates: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, df, p_value, min_expected; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p_value', 'min_expected'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('chi_square_independence', fields, ...
                                 {counts}, rows, cols, yates);
end
