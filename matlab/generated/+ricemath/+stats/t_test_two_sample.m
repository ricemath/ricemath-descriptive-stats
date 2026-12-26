function varargout = t_test_two_sample(x, y, variances, confidence)
% T_TEST_TWO_SAMPLE Two-sample t test; variances 0 pooled, 1 Welch; confidence is a fraction.
%   result = ricemath.stats.t_test_two_sample(x, y, variances, confidence)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('t_test_two_sample', fields, ...
                                 {x, y}, variances, confidence);
end
