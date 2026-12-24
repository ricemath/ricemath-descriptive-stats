function varargout = kde_gaussian(data, bandwidth, at)
% KDE_GAUSSIAN Gaussian kernel density at one point, in 1 per unit of the data.
%
%   result = ricemath.stats.kde_gaussian(data, bandwidth, at)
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kde_gaussian', fields, ...
                                 {data}, bandwidth, at);
end
