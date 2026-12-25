function varargout = kaplan_meier(values, detected, censoring)
% KAPLAN_MEIER Product-limit estimate: steps written to the three output buffers and a summary.
%   result = ricemath.stats.kaplan_meier(values, detected, censoring)
% Inputs:
%   values: real numeric vector; copied before the call.
%   detected: real numeric vector; copied before the call.
%   censoring: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields values, cdf, variance, steps, below_first, below_first_variance (fields of several values are column vectors); a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'values*', 'cdf*', 'variance*', 'steps', 'below_first', 'below_first_variance'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kaplan_meier', fields, ...
                                 {values, detected}, censoring);
end
