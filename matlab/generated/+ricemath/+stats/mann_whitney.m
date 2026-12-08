function varargout = mann_whitney(x, y, alternative, method, continuity)
% MANN_WHITNEY Mann-Whitney U statistic and p-value.
%
%   result = ricemath.stats.mann_whitney(x, y, alternative, method, continuity)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   alternative: integer code; an array broadcasts and keeps its shape.
%   method: integer code; an array broadcasts and keeps its shape.
%   continuity: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, p_value; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('mann_whitney', fields, ...
                                 {x, y}, alternative, method, continuity);
end
