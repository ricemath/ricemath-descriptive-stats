function result = pearson(x, y)
% PEARSON Pearson correlation, unitless.
%
%   result = ricemath.stats.pearson(x, y)
%
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%
% Outputs:
%   result: the value; a single input gives a single result.
%
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    result = ricemath_stats_call('pearson', fields, ...
                                 {x, y});
end
