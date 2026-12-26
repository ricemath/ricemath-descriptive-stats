function varargout = compare_two_groups(x, y, confidence)
% COMPARE_TWO_GROUPS Compare two independent groups in one record (Welch); confidence is a fraction.
%   result = ricemath.stats.compare_two_groups(x, y, confidence)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   confidence: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields count_x, count_y, mean_x, mean_y, difference, t, df, p_two_sided, difference_low, difference_high, cohen_d, hedges_g, g_low, g_high; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'count_x', 'count_y', 'mean_x', 'mean_y', 'difference', 't', 'df', 'p_two_sided', 'difference_low', 'difference_high', 'cohen_d', 'hedges_g', 'g_low', 'g_high'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('compare_two_groups', fields, ...
                                 {x, y}, confidence);
end
