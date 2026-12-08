function varargout = wilcoxon(data, zero, alternative, method, continuity)
% WILCOXON Wilcoxon signed-rank statistic and p-value.
%
%   result = ricemath.stats.wilcoxon(data, zero, alternative, method, continuity)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   zero: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('wilcoxon', fields, ...
                                 {data}, zero, alternative, method, continuity);
end
