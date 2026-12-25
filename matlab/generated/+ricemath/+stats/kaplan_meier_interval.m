function varargout = kaplan_meier_interval(cdf, variance, censoring, level)
% KAPLAN_MEIER_INTERVAL Confidence interval of a product-limit value, unitless.
%   result = ricemath.stats.kaplan_meier_interval(cdf, variance, censoring, level)
% Inputs:
%   cdf: real value, unitless; an array broadcasts and keeps its shape.
%   variance: real value, unitless; an array broadcasts and keeps its shape.
%   censoring: integer code; an array broadcasts and keeps its shape.
%   level: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields lower, upper; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'lower', 'upper'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kaplan_meier_interval', fields, ...
                                 [], cdf, variance, censoring, level);
end
