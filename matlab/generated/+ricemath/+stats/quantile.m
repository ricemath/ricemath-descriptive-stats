function varargout = quantile(data, p, kind)
% QUANTILE Quantile, in the unit of the data; sorts the data in place.
%
%   result = ricemath.stats.quantile(data, p, kind)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   p: real value, unitless; an array broadcasts and keeps its shape.
%   kind: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('quantile', fields, ...
                                 {data}, p, kind);
end
