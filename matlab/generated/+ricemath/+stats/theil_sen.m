function varargout = theil_sen(x, y, work, level)
% THEIL_SEN Theil-Sen line with a slope range at a confidence level; the work buffer is overwritten.
%
%   result = ricemath.stats.theil_sen(x, y, work, level)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   work: real numeric vector; copied before the call.
%   level: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields slope, intercept, slope_lower, slope_upper; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'slope', 'intercept', 'slope_lower', 'slope_upper'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('theil_sen', fields, ...
                                 {x, y, work}, level);
end
