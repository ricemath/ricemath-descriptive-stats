function varargout = reject(p, alpha, method)
% REJECT Rejection flags (0 or 1 bytes) at level alpha; count is the number rejected.
%   result = ricemath.stats.reject(p, alpha, method)
% Inputs:
%   p: real numeric vector; copied before the call.
%   alpha: real value, unitless; an array broadcasts and keeps its shape.
%   method: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields flags, count (fields of several values are column vectors); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'flags*', 'count'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('reject', fields, ...
                                 {p}, alpha, method);
end
