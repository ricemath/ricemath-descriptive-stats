function result = version()
% VERSION Version text of the C library.
%
%   result = ricemath.stats.version()
%
% Inputs:
%
% Outputs:
%   result: the value; a single input gives a single result.
%
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_descriptive_stats_mex('version');
end
