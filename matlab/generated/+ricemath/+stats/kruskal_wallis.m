function varargout = kruskal_wallis(values, sizes)
% KRUSKAL_WALLIS Kruskal-Wallis test; scratch holds 2 N values and order holds N indexes.
%   result = ricemath.stats.kruskal_wallis(values, sizes)
% Inputs:
%   values: real numeric vector; copied before the call.
%   sizes: integer vector, non-negative; uint64 keeps exact counts.
%
% Outputs:
%   result: struct with the fields h, df, p_value, tie_correction; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'h', 'df', 'p_value', 'tie_correction'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kruskal_wallis', fields, ...
                                 {values, sizes});
end
