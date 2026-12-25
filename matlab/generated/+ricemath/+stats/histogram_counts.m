function varargout = histogram_counts(data, edges)
% HISTOGRAM_COUNTS Histogram counts for the bin edges; inside is the number of values inside the edges.
%   result = ricemath.stats.histogram_counts(data, edges)
% Inputs:
%   data: real numeric vector; copied before the call.
%   edges: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields counts, inside (fields of several values are column vectors); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'counts*', 'inside'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_counts', fields, ...
                                 {data, edges});
end
