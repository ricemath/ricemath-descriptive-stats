function varargout = logrank_test(x, x_detected, y, y_detected, censoring, weight, alternative)
% LOGRANK_TEST Two-sample test with limits (weight 0 log-rank, 1 Gehan): score, variance, statistic and
%   p-value.
%   result = ricemath.stats.logrank_test(x, x_detected, y, y_detected, censoring, weight, alternative)
% Inputs:
%   x: real numeric vector; copied before the call.
%   x_detected: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   y_detected: real numeric vector; copied before the call.
%   censoring: integer code; an array broadcasts and keeps its shape.
%   weight: integer code; an array broadcasts and keeps its shape.
%   alternative: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields score, variance, statistic, p_value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'score', 'variance', 'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('logrank_test', fields, ...
                                 {x, x_detected, y, y_detected}, censoring, weight, alternative);
end
