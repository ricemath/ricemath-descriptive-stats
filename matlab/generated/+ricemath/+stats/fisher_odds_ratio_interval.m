function varargout = fisher_odds_ratio_interval(table, confidence, alternative)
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
%   result: struct with the fields lower, upper; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'lower', 'upper'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('fisher_odds_ratio_interval', fields, ...
                                 table, confidence, alternative);
end
