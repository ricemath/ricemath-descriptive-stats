function varargout = p_adjust(p, method)
% P_ADJUST Adjusted p-values; method is a code 0 to 6: bonferroni, sidak, holm, holm-sidak, hochberg,
%   bh, by.
%   result = ricemath.stats.p_adjust(p, method)
% Inputs:
%   p: real numeric vector; copied before the call.
%   method: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: column vector in input order (tables use row order); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('p_adjust', fields, ...
                                 {p}, method);
end
