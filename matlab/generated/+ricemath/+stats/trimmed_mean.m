function result = trimmed_mean(data, proportion)
% TRIMMED_MEAN Trimmed mean, in the unit of the data; sorts the data in place.
%
%   result = ricemath.stats.trimmed_mean(data, proportion)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   proportion: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: the value; a single input gives a single result.
%
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    result = ricemath_stats_call('trimmed_mean', fields, ...
                                 {data}, proportion);
end
