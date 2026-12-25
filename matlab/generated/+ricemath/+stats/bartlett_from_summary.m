function varargout = bartlett_from_summary(n, variance, group_count)
% BARTLETT_FROM_SUMMARY Bartlett test from counts and variances.
%   result = ricemath.stats.bartlett_from_summary(n, variance, group_count)
% Inputs:
%   n: real numeric vector; copied before the call.
%   variance: real numeric vector; copied before the call.
%   group_count: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, df, p; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('bartlett_from_summary', fields, ...
                                 {n, variance}, group_count);
end
