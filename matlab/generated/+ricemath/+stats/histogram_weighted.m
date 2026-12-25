function varargout = histogram_weighted(data, weights, edges)
% HISTOGRAM_WEIGHTED Weighted histogram sums; the result is the total weight inside the edges.
%   result = ricemath.stats.histogram_weighted(data, weights, edges)
% Inputs:
%   data: real numeric vector; copied before the call.
%   weights: real numeric vector; copied before the call.
%   edges: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields sums, total (fields of several values are column vectors); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'sums*', 'total'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_weighted', fields, ...
                                 {data, weights, edges});
end
