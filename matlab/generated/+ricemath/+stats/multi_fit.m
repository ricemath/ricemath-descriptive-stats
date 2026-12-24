function varargout = multi_fit(design, y, work, coef, se, columns)
% MULTI_FIT Multiple linear fit of a row-major design matrix; the caller gives the work, coefficient
%   and error buffers.
%
%   result = ricemath.stats.multi_fit(design, y, work, coef, se, columns)
%
% Inputs:
%   design: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   work: real numeric vector; copied before the call.
%   coef: real numeric vector; copied before the call.
%   se: real numeric vector; copied before the call.
%   columns: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('multi_fit', fields, ...
                                 {design, y, work, coef, se}, columns);
end
