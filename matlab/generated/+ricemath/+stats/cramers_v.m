function varargout = cramers_v(table, rows, cols)
% CRAMERS_V Cramer's V of a row-major table, unitless.
%   result = ricemath.stats.cramers_v(table, rows, cols)
% Inputs:
%   table: 2 by 2 matrix of counts (unitless), non-negative integers.
%   rows: integer code; an array broadcasts and keeps its shape.
%   cols: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: the value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('cramers_v', fields, ...
                                 table, rows, cols);
end
