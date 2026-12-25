function varargout = anderson_darling_k_sample(data, sizes)
% ANDERSON_DARLING_K_SAMPLE Anderson-Darling k-sample test of pooled data cut into samples by sizes.
%   result = ricemath.stats.anderson_darling_k_sample(data, sizes)
% Inputs:
%   data: real numeric vector; copied before the call.
%   sizes: real numeric vector; copied before the call.
%
% Outputs:
%   result: column vector of values, one per bin or lag; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'mean', 'variance', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('anderson_darling_k_sample', fields, ...
                                 {data, sizes});
end
