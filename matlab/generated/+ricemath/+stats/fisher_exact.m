function varargout = fisher_exact(table, alternative)
% FISHER_EXACT Fisher exact test of a 2 by 2 table: odds ratio and p-value.
%
%   result = ricemath.stats.fisher_exact(table, alternative)
%
% Inputs:
%   table: 2 by 2 matrix of counts (unitless), non-negative integers.
%   alternative: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, p_value; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('fisher_exact', fields, ...
                                 table, alternative);
end
