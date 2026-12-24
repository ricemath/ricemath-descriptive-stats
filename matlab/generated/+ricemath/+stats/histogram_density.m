function varargout = histogram_density(data, edges, counts, density)
% HISTOGRAM_DENSITY Histogram density for the bin edges, in 1 per unit of the data.
%
%   result = ricemath.stats.histogram_density(data, edges, counts, density)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   edges: real numeric vector; copied before the call.
%   counts: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_density', fields, ...
                                 {data, edges, counts, density});
end
