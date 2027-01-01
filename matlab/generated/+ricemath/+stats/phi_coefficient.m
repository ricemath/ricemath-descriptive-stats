function varargout = phi_coefficient(counts)
% PHI_COEFFICIENT Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
%   result = ricemath.stats.phi_coefficient(counts)
% Inputs:
%   counts: integer vector, non-negative; uint64 keeps exact counts.
%
% Outputs:
%   result: column vector of values, one per bin or lag; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('phi_coefficient', fields, ...
                                 {counts});
end
