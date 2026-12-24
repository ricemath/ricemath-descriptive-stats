function varargout = linear_band(x, y, at, level)
% LINEAR_BAND Fitted value at one x with confidence and prediction limits, in the unit of y.
%
%   result = ricemath.stats.linear_band(x, y, at, level)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   at: real value, unitless; an array broadcasts and keeps its shape.
%   level: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields estimate, conf_lower, conf_upper, pred_lower, pred_upper; a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {'estimate', 'conf_lower', 'conf_upper', 'pred_lower', 'pred_upper'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('linear_band', fields, ...
                                 {x, y}, at, level);
end
