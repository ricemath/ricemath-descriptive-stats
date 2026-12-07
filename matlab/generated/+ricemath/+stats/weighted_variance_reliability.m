function varargout = weighted_variance_reliability(data, weights)
% WEIGHTED_VARIANCE_RELIABILITY Reliability-weighted variance, in the squared unit of the data.
%
%   result = ricemath.stats.weighted_variance_reliability(data, weights)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   weights: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('weighted_variance_reliability', fields, ...
                                 {data, weights});
end
