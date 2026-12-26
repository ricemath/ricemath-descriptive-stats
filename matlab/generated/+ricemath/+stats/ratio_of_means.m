function varargout = ratio_of_means(x, y, variances, confidence)
% RATIO_OF_MEANS Ratio of two sample means with Fieller limits (variances 0 pooled, 1 Welch); a missing
%   limit is NaN and kind says which.
%   result = ricemath.stats.ratio_of_means(x, y, variances, confidence)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   variances: integer code; an array broadcasts and keeps its shape.
%   confidence: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields ratio, df, t_quantile, lower, upper, up_to, from, kind; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'ratio', 'df', 't_quantile', 'lower', 'upper', 'up_to', 'from', 'kind'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('ratio_of_means', fields, ...
                                 {x, y}, variances, confidence);
end
