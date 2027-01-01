function varargout = generalized_kendall(x, x_detected, y, y_detected, x_censoring, y_censoring, alternative)
% GENERALIZED_KENDALL Generalized Kendall test with limits in both variables: coefficient, score, variance,
%   statistic and p-value.
%   result = ricemath.stats.generalized_kendall(x, x_detected, y, y_detected, x_censoring, y_censoring, alternative)
% Inputs:
%   x: real numeric vector; copied before the call.
%   x_detected: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   y_detected: real numeric vector; copied before the call.
%   x_censoring: integer code; an array broadcasts and keeps its shape.
%   y_censoring: integer code; an array broadcasts and keeps its shape.
%   alternative: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields tau, score, variance, statistic, p_value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'tau', 'score', 'variance', 'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('generalized_kendall', fields, ...
                                 {x, x_detected, y, y_detected}, x_censoring, y_censoring, alternative);
end
