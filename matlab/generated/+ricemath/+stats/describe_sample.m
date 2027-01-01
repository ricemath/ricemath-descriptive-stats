function varargout = describe_sample(data, confidence)
% DESCRIBE_SAMPLE Describe one sample in one record; work has the length of data or more; confidence is a
%   fraction.
%   result = ricemath.stats.describe_sample(data, confidence)
% Inputs:
%   data: real numeric vector; copied before the call.
%   confidence: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields count, mean, variance, std_dev, std_error, mean_low, mean_high, smallest, q1, median, q3, largest, iqr, skewness, has_skewness, kurtosis, has_kurtosis; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'count', 'mean', 'variance', 'std_dev', 'std_error', 'mean_low', 'mean_high', 'smallest', 'q1', 'median', 'q3', 'largest', 'iqr', 'skewness', 'has_skewness', 'kurtosis', 'has_kurtosis'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('describe_sample', fields, ...
                                 {data}, confidence);
end
