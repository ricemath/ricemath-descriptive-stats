function varargout = iqr(data, kind)
% IQR Interquartile range, in the unit of the data; sorts the data in place.
%
%   result = ricemath.stats.iqr(data, kind)
%
% Inputs:
%   data: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('iqr', fields, ...
                                 {data}, kind);
end
