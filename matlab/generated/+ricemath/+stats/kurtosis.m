function varargout = kurtosis(data, bias)
% KURTOSIS Excess kurtosis, unitless.
%
%   result = ricemath.stats.kurtosis(data, bias)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   bias: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kurtosis', fields, ...
                                 {data}, bias);
end
