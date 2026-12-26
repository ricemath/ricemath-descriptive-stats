function varargout = t_test_paired(x, y, confidence)
% T_TEST_PAIRED Paired t test of x minus y; confidence is a fraction.
%   result = ricemath.stats.t_test_paired(x, y, confidence)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   confidence: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, df, p_two_sided, p_less, p_greater, estimate, standard_error, ci_low, ci_high; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p_two_sided', 'p_less', 'p_greater', 'estimate', 'standard_error', 'ci_low', 'ci_high'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('t_test_paired', fields, ...
                                 {x, y}, confidence);
end
