function varargout = hodges_lehmann_shift(x, y)
% HODGES_LEHMANN_SHIFT Hodges-Lehmann shift of two samples, in the unit of the data.
%
%   result = ricemath.stats.hodges_lehmann_shift(x, y)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('hodges_lehmann_shift', fields, ...
                                 {x, y});
end
