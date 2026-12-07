function varargout = rank(data, method)
% RANK Ranks of the data; the order buffer and the output both hold one value per datum.
%
%   result = ricemath.stats.rank(data, method)
%
% Inputs:
%   data: real numeric vector; copied before the call.
%   method: integer code; an array broadcasts and keeps its shape.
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
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('rank', fields, ...
                                 {data}, method);
end
