function varargout = anderson_darling_one_sample(cdf_values)
% ANDERSON_DARLING_ONE_SAMPLE Anderson-Darling one-sample test of CDF values (the input is reordered): statistic and
%   p-value.
%   result = ricemath.stats.anderson_darling_one_sample(cdf_values)
% Inputs:
%   cdf_values: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields statistic, p_value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('anderson_darling_one_sample', fields, ...
                                 {cdf_values});
end
