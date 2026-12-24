function varargout = histogram_weighted_density(data, weights, edges, density)
% HISTOGRAM_WEIGHTED_DENSITY Weighted histogram density for the bin edges, in 1 per unit of the data.
%
%   result = ricemath.stats.histogram_weighted_density(data, weights, edges, density)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   weights: real numeric vector; copied before the call.
%   edges: real numeric vector; copied before the call.
%   density: real numeric vector; copied before the call.
%
% Outputs:
%   result: column vector (one column per broadcast option); a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_weighted_density', fields, ...
                                 {data, weights, edges, density});
end
