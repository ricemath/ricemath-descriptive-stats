function varargout = winsorized_mean(data, proportion)
% WINSORIZED_MEAN Winsorized mean, in the unit of the data; sorts the data in place.
%
%   result = ricemath.stats.winsorized_mean(data, proportion)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   proportion: real value, unitless; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('winsorized_mean', fields, ...
                                 {data}, proportion);
end
