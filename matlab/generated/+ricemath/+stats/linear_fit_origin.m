function varargout = linear_fit_origin(x, y)
% LINEAR_FIT_ORIGIN Fit of a line through the origin: slope, error, r squared and slope test.
%
%   result = ricemath.stats.linear_fit_origin(x, y)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields slope, slope_se, r_squared, residual_sd, t_slope, p_slope, df; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'slope', 'slope_se', 'r_squared', 'residual_sd', 't_slope', 'p_slope', 'df'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('linear_fit_origin', fields, ...
                                 {x, y});
end
