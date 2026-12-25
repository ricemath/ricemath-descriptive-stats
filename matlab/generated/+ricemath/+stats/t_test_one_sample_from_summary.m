function varargout = t_test_one_sample_from_summary(mean, sd, n, mu0, confidence)
% T_TEST_ONE_SAMPLE_FROM_SUMMARY One-sample t test from the mean, standard deviation and count.
%   result = ricemath.stats.t_test_one_sample_from_summary(mean, sd, n, mu0, confidence)
% Inputs:
%   mean: real value, unitless; an array broadcasts and keeps its shape.
%   sd: real value, unitless; an array broadcasts and keeps its shape.
%   n: integer code; an array broadcasts and keeps its shape.
%   mu0: real value, unitless; an array broadcasts and keeps its shape.
%   confidence: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p_two_sided', 'p_less', 'p_greater', 'estimate', 'standard_error', 'ci_low', 'ci_high'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('t_test_one_sample_from_summary', fields, ...
                                 [], mean, sd, n, mu0, confidence);
end
