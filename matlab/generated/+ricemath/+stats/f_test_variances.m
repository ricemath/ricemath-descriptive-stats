function varargout = f_test_variances(x, y)
% F_TEST_VARIANCES F test of two variances.
%   result = ricemath.stats.f_test_variances(x, y)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields statistic, df1, df2, p_less, p_greater, p_two_sided; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df1', 'df2', 'p_less', 'p_greater', 'p_two_sided'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('f_test_variances', fields, ...
                                 {x, y});
end
