function varargout = autocovariance_unbiased(data, out, max_lag)
% AUTOCOVARIANCE_UNBIASED Unbiased autocovariance for lags 0 to `max_lag`, in the squared unit of the data.
%
%   result = ricemath.stats.autocovariance_unbiased(data, out, max_lag)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   out: real numeric vector; copied before the call.
%   max_lag: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('autocovariance_unbiased', fields, ...
                                 {data, out}, max_lag);
end
