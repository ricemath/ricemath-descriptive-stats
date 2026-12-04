function result = median(data)
% MEDIAN Median, in the unit of the data; sorts the data in place.
%
%   result = ricemath.stats.median(data)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%
% Outputs:
%   result: the value; a single input gives a single result.
%
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    result = ricemath_stats_call('median', fields, ...
                                 {data});
end
