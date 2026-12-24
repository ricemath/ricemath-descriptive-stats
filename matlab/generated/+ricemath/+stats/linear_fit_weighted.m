function varargout = linear_fit_weighted(x, y, weights)
% LINEAR_FIT_WEIGHTED Weighted straight-line fit of y on x; the weights are not negative.
%
%   result = ricemath.stats.linear_fit_weighted(x, y, weights)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   weights: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields slope, intercept, slope_se, intercept_se, covariance, r_squared, residual_sd, t_slope, p_slope, df; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'slope', 'intercept', 'slope_se', 'intercept_se', 'covariance', 'r_squared', 'residual_sd', 't_slope', 'p_slope', 'df'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('linear_fit_weighted', fields, ...
                                 {x, y, weights});
end
