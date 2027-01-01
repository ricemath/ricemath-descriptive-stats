function varargout = expected_counts(counts, rows, cols)
% EXPECTED_COUNTS Expected counts of a row-major table; out holds rows times cols values.
%   result = ricemath.stats.expected_counts(counts, rows, cols)
% Inputs:
%   counts: integer vector, non-negative; uint64 keeps exact counts.
%   rows: integer code; an array broadcasts and keeps its shape.
%   cols: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: column vector in input order (tables use row order); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('expected_counts', fields, ...
                                 {counts}, rows, cols);
end
