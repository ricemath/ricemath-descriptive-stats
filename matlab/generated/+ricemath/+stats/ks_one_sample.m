function varargout = ks_one_sample(cdf_values, method)
% KS_ONE_SAMPLE Kolmogorov-Smirnov one-sample test of CDF values (the input is reordered): statistic and
%   p-value.
%   result = ricemath.stats.ks_one_sample(cdf_values, method)
% Inputs:
%   cdf_values: real numeric vector; copied before the call.
%   method: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, p_value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('ks_one_sample', fields, ...
                                 {cdf_values}, method);
end
