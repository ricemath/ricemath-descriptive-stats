function varargout = kolmogorov_exact_sf(n, d)
% KOLMOGOROV_EXACT_SF Exact Kolmogorov tail probability of n values at distance d, unitless.
%   result = ricemath.stats.kolmogorov_exact_sf(n, d)
% Inputs:
%   n: integer code; an array broadcasts and keeps its shape.
%   d: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: column vector of values, one per bin or lag; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kolmogorov_exact_sf', fields, ...
                                 [], n, d);
end
