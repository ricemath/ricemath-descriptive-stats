function varargout = ratio_of_means_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)
% RATIO_OF_MEANS_FROM_SUMMARY Ratio of two sample means from means, standard deviations and counts; a missing limit is
%   NaN and kind says which.
%   result = ricemath.stats.ratio_of_means_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)
% Inputs:
%   mean1: real value, unitless; an array broadcasts and keeps its shape.
%   sd1: real value, unitless; an array broadcasts and keeps its shape.
%   n1: integer code; an array broadcasts and keeps its shape.
%   mean2: real value, unitless; an array broadcasts and keeps its shape.
%   sd2: real value, unitless; an array broadcasts and keeps its shape.
%   n2: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('ratio_of_means_from_summary', fields, ...
                                 [], mean1, sd1, n1, mean2, sd2, n2, variances, confidence);
end
