function varargout = compare_paired(before, after, confidence)
% COMPARE_PAIRED Compare paired values (before, after) in one record; confidence is a fraction.
%   result = ricemath.stats.compare_paired(before, after, confidence)
% Inputs:
%   before: real numeric vector; copied before the call.
%   after: real numeric vector; copied before the call.
%   confidence: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields count, mean_difference, sd_difference, t, df, p_two_sided, difference_low, difference_high, effect_dz, dz_low, dz_high; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'count', 'mean_difference', 'sd_difference', 't', 'df', 'p_two_sided', 'difference_low', 'difference_high', 'effect_dz', 'dz_low', 'dz_high'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('compare_paired', fields, ...
                                 {before, after}, confidence);
end
