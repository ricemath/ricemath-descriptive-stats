function varargout = variance(data, bias)
% VARIANCE Variance, in the squared unit of the data.
%
%   result = ricemath.stats.variance(data, bias)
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('variance', fields, ...
                                 {data}, bias);
end
