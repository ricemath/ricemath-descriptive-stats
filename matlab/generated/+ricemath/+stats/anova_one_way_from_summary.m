function varargout = anova_one_way_from_summary(n, mean, sd, group_count)
% ANOVA_ONE_WAY_FROM_SUMMARY One-way analysis of variance from counts, means and standard deviations.
%   result = ricemath.stats.anova_one_way_from_summary(n, mean, sd, group_count)
% Inputs:
%   n: real numeric vector; copied before the call.
%   mean: real numeric vector; copied before the call.
%   sd: real numeric vector; copied before the call.
%   group_count: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields ss_between, ss_within, ss_total, df_between, df_within, ms_between, ms_within, f, p_value, eta_squared, omega_squared; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'ss_between', 'ss_within', 'ss_total', 'df_between', 'df_within', 'ms_between', 'ms_within', 'f', 'p_value', 'eta_squared', 'omega_squared'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('anova_one_way_from_summary', fields, ...
                                 {n, mean, sd}, group_count);
end
