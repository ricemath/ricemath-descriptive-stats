function varargout = spearman(x, y)
% SPEARMAN Spearman rank correlation, unitless.
%
%   result = ricemath.stats.spearman(x, y)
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
    [varargout{1:max(1, nargout)}] = ricemath_stats_call('spearman', fields, ...
                                 {x, y});
end
