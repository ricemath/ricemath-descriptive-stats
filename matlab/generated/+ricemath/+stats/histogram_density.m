function varargout = histogram_density(data, edges)
% HISTOGRAM_DENSITY Histogram density for the bin edges, in 1 per unit of the data.
%   result = ricemath.stats.histogram_density(data, edges)
% Inputs:
%   data: real numeric vector; copied before the call.
%   edges: real numeric vector; copied before the call.
%
% Outputs:
%   result: column vector of values, one per bin or lag; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_density', fields, ...
                                 {data, edges});
end
