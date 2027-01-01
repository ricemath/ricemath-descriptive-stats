function varargout = anova_one_way_from_summary(n, mean, sd)
% ANOVA_ONE_WAY_FROM_SUMMARY One-way analysis of variance from counts, means and standard deviations.
%   result = ricemath.stats.anova_one_way_from_summary(n, mean, sd)
% Inputs:
%   n: integer vector, non-negative; uint64 keeps exact counts.
%   mean: real numeric vector; copied before the call.
%   sd: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields ss_between, ss_within, ss_total, df_between, df_within, ms_between, ms_within, f, p_value, eta_squared, omega_squared; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'ss_between', 'ss_within', 'ss_total', 'df_between', 'df_within', 'ms_between', 'ms_within', 'f', 'p_value', 'eta_squared', 'omega_squared'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('anova_one_way_from_summary', fields, ...
                                 {n, mean, sd});
end
