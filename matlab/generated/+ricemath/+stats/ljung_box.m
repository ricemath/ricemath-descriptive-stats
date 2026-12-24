function varargout = ljung_box(data, max_lag)
% LJUNG_BOX Ljung-Box statistic for lags 1 to `max_lag`, unitless.
%
%   result = ricemath.stats.ljung_box(data, max_lag)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   max_lag: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('ljung_box', fields, ...
                                 {data}, max_lag);
end
