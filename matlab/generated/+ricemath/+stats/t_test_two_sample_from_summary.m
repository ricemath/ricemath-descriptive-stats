function varargout = t_test_two_sample_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)
% T_TEST_TWO_SAMPLE_FROM_SUMMARY Two-sample t test from the means, standard deviations and counts.
%   result = ricemath.stats.t_test_two_sample_from_summary(mean1, sd1, n1, mean2, sd2, n2, variances, confidence)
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
%   result: struct with the fields statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p_two_sided', 'p_less', 'p_greater', 'estimate', 'standard_error', 'ci_low', 'ci_high'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('t_test_two_sample_from_summary', fields, ...
                                 [], mean1, sd1, n1, mean2, sd2, n2, variances, confidence);
end
