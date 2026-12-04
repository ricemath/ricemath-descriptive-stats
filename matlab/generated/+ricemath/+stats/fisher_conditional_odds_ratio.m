function result = fisher_conditional_odds_ratio(table)
% FISHER_CONDITIONAL_ODDS_RATIO Conditional odds ratio of a 2 by 2 table, unitless.
%
%   result = ricemath.stats.fisher_conditional_odds_ratio(table)
%
% Inputs:
%   table: 2 by 2 matrix of counts (unitless), non-negative integers.
%
% Outputs:
%   result: the value, same shape as the broadcast inputs.
%   A single input gives a single result.
%
% Errors:
%   ricemath:stats:<kind name> with the field and reason of the C error detail.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    result = ricemath_stats_call('fisher_conditional_odds_ratio', fields, ...
                                 table);
end
