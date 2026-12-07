function varargout = weighted_quantile(data, weights, p)
% WEIGHTED_QUANTILE Weighted quantile, in the unit of the data; reorders both inputs.
%
%   result = ricemath.stats.weighted_quantile(data, weights, p)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   weights: real numeric vector; copied before the call.
%   p: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: the value; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('weighted_quantile', fields, ...
                                 {data, weights}, p);
end
