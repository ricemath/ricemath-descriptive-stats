function varargout = poly_fit(x, y, degree, center)
% POLY_FIT Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and
%   error buffers.
%   result = ricemath.stats.poly_fit(x, y, degree, center)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   degree: integer code; an array broadcasts and keeps its shape.
%   center: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields coef, se, r_squared, residual_sd, df (fields of several values are column vectors); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'coef*', 'se*', 'r_squared', 'residual_sd', 'df'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('poly_fit', fields, ...
                                 {x, y}, degree, center);
end
