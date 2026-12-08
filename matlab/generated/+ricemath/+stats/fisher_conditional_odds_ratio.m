function varargout = fisher_conditional_odds_ratio(table)
% FISHER_CONDITIONAL_ODDS_RATIO Conditional odds ratio of a 2 by 2 table, unitless.
%
%   result = ricemath.stats.fisher_conditional_odds_ratio(table)
%
% Inputs:
%   table: 2 by 2 matrix of counts (unitless), non-negative integers.
%
% Outputs:
%   result: the value; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('fisher_conditional_odds_ratio', fields, ...
                                 table);
end
