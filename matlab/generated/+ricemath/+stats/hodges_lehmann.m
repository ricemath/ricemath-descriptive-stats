function varargout = hodges_lehmann(data)
% HODGES_LEHMANN Hodges-Lehmann location, in the unit of the data.
%
%   result = ricemath.stats.hodges_lehmann(data)
%
% Inputs:
%   data: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('hodges_lehmann', fields, ...
                                 {data});
end
