function varargout = histogram_equal_counts(data, counts, inside, lo, hi, bins)
% HISTOGRAM_EQUAL_COUNTS Histogram counts for equal bins from lo to hi; inside is the number of values inside.
%
%   result = ricemath.stats.histogram_equal_counts(data, counts, inside, lo, hi, bins)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   counts: real numeric vector; copied before the call.
%   inside: real numeric vector; copied before the call.
%   lo: real value, unitless; an array broadcasts and keeps its shape.
%   hi: real value, unitless; an array broadcasts and keeps its shape.
%   bins: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: column vector (one column per broadcast option); a single input gives a single result.
%
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('histogram_equal_counts', fields, ...
                                 {data, counts, inside}, lo, hi, bins);
end
