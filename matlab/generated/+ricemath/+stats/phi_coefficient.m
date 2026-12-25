function varargout = phi_coefficient(a, b, c, d)
% PHI_COEFFICIENT Phi coefficient of a 2 by 2 table given as a, b, c, d counts, unitless.
%   result = ricemath.stats.phi_coefficient(a, b, c, d)
% Inputs:
%   a: integer code; an array broadcasts and keeps its shape.
%   b: integer code; an array broadcasts and keeps its shape.
%   c: integer code; an array broadcasts and keeps its shape.
%   d: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: the value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('phi_coefficient', fields, ...
                                 [], a, b, c, d);
end
