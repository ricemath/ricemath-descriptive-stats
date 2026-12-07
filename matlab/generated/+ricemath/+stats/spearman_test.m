function varargout = spearman_test(x, y, alternative)
% SPEARMAN_TEST Spearman correlation and p-value, both unitless.
%
%   result = ricemath.stats.spearman_test(x, y, alternative)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('spearman_test', fields, ...
                                 {x, y}, alternative);
end
