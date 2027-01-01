function varargout = g_test_gof(observed, expected, estimated_parameters)
% G_TEST_GOF G test of goodness of fit of counts to expected counts.
%   result = ricemath.stats.g_test_gof(observed, expected, estimated_parameters)
% Inputs:
%   observed: integer vector, non-negative; uint64 keeps exact counts.
%   expected: real numeric vector; copied before the call.
%   estimated_parameters: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, df, p_value, min_expected; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p_value', 'min_expected'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('g_test_gof', fields, ...
                                 {observed, expected}, estimated_parameters);
end
