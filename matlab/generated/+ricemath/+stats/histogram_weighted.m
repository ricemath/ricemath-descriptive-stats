function varargout = histogram_weighted(data, weights, edges, sums)
% HISTOGRAM_WEIGHTED Weighted histogram sums; the result is the total weight inside the edges.
%
%   result = ricemath.stats.histogram_weighted(data, weights, edges, sums)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   weights: real numeric vector; copied before the call.
%   edges: real numeric vector; copied before the call.
%   sums: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_weighted', fields, ...
                                 {data, weights, edges, sums});
end
