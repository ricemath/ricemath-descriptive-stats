function varargout = poly_fit(x, y, work, coef, se, degree, center)
% POLY_FIT Polynomial fit in powers of x minus the center; the caller gives the work, coefficient and
%   error buffers.
%
%   result = ricemath.stats.poly_fit(x, y, work, coef, se, degree, center)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   work: real numeric vector; copied before the call.
%   coef: real numeric vector; copied before the call.
%   se: real numeric vector; copied before the call.
%   degree: integer code; an array broadcasts and keeps its shape.
%   center: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields r_squared, residual_sd, df; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'r_squared', 'residual_sd', 'df'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('poly_fit', fields, ...
                                 {x, y, work, coef, se}, degree, center);
end
