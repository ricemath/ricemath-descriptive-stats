function varargout = histogram_equal_counts(data, lo, hi, bins)
% HISTOGRAM_EQUAL_COUNTS Histogram counts for equal bins from lo to hi; inside is the number of values inside.
%   result = ricemath.stats.histogram_equal_counts(data, lo, hi, bins)
% Inputs:
%   data: real numeric vector; copied before the call.
%   lo: real value, unitless; an array broadcasts and keeps its shape.
%   hi: real value, unitless; an array broadcasts and keeps its shape.
%   bins: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields counts, inside (fields of several values are column vectors); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'counts*', 'inside'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_equal_counts', fields, ...
                                 {data}, lo, hi, bins);
end
