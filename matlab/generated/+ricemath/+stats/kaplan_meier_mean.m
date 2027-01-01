function varargout = kaplan_meier_mean(values, detected, censoring)
% KAPLAN_MEIER_MEAN Mean of the product-limit estimate and the variance of the mean.
%   result = ricemath.stats.kaplan_meier_mean(values, detected, censoring)
% Inputs:
%   values: real numeric vector; copied before the call.
%   detected: real numeric vector; copied before the call.
%   censoring: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields mean, variance, restricted; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'mean', 'variance', 'restricted'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kaplan_meier_mean', fields, ...
                                 {values, detected}, censoring);
end
