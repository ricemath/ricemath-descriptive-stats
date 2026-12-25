function varargout = kruskal_wallis(values, sizes, group_count)
% KRUSKAL_WALLIS Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
%   result = ricemath.stats.kruskal_wallis(values, sizes, group_count)
% Inputs:
%   values: real numeric vector; copied before the call.
%   sizes: real numeric vector; copied before the call.
%   group_count: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields h, df, p_value, tie_correction; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'h', 'df', 'p_value', 'tie_correction'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kruskal_wallis', fields, ...
                                 {values, sizes}, group_count);
end
