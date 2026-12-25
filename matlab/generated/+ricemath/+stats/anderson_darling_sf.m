function varargout = anderson_darling_sf(x, copies)
% ANDERSON_DARLING_SF Anderson-Darling limit-law tail probability, unitless.
%   result = ricemath.stats.anderson_darling_sf(x, copies)
% Inputs:
%   x: real value, unitless; an array broadcasts and keeps its shape.
%   copies: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: the value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('anderson_darling_sf', fields, ...
                                 [], x, copies);
end
