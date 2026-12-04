function result = version()
% VERSION Version text of the ricemath-stats C library.
%
%   result = ricemath.stats.version()
%
% Outputs:
%   result: character vector, the crate version.
%
% Errors:
%   none.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_stats_mex('version');
end
