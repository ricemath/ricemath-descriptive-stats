function varargout = kaplan_meier_quantile(steps_values, steps_cdf, p, below_first)
% KAPLAN_MEIER_QUANTILE Quantile of the product-limit estimate, in the unit of the data.
%   result = ricemath.stats.kaplan_meier_quantile(steps_values, steps_cdf, p, below_first)
% Inputs:
%   steps_values: real numeric vector; copied before the call.
%   steps_cdf: real numeric vector; copied before the call.
%   p: real value, unitless; an array broadcasts and keeps its shape.
%   below_first: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: column vector of values, one per bin or lag; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kaplan_meier_quantile', fields, ...
                                 {steps_values, steps_cdf}, p, below_first);
end
