function varargout = hedges_g(x, y)
% HEDGES_G Hedges g effect size of two samples, unitless.
%   result = ricemath.stats.hedges_g(x, y)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%
% Outputs:
%   result: the value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('hedges_g', fields, ...
                                 {x, y});
end
