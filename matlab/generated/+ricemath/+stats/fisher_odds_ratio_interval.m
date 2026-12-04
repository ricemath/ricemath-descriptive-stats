function result = fisher_odds_ratio_interval(table, confidence, alternative)
% FISHER_ODDS_RATIO_INTERVAL Odds ratio interval of a 2 by 2 table, unitless.
%
%   result = ricemath.stats.fisher_odds_ratio_interval(table, confidence, alternative)
%
% Inputs:
%   table: 2 by 2 matrix of counts (unitless), non-negative integers.
%   confidence: real value, unitless; an array broadcasts and keeps its shape.
%   alternative: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields lower, upper.
%   A single input gives a single result.
%
% Errors:
%   ricemath:stats:<kind name> with the field and reason of the C error detail.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'lower', 'upper'};
    result = ricemath_stats_call('fisher_odds_ratio_interval', fields, ...
                                 table, confidence, alternative);
end
