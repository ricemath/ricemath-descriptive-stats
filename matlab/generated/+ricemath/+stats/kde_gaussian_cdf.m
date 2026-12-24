function varargout = kde_gaussian_cdf(data, bandwidth, at)
% KDE_GAUSSIAN_CDF Gaussian kernel cumulative distribution at one point, unitless.
%
%   result = ricemath.stats.kde_gaussian_cdf(data, bandwidth, at)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   bandwidth: real value, unitless; an array broadcasts and keeps its shape.
%   at: real value, unitless; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kde_gaussian_cdf', fields, ...
                                 {data}, bandwidth, at);
end
