function varargout = sort_values(data)
% SORT_VALUES Sort the values in place, ascending.
%
%   result = ricemath.stats.sort_values(data)
%
% Inputs:
%   data: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('sort_values', fields, ...
                                 {data});
end
