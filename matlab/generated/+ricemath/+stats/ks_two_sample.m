function varargout = ks_two_sample(x, y, method)
% KS_TWO_SAMPLE Kolmogorov-Smirnov two-sample test: statistic and p-value.
%   result = ricemath.stats.ks_two_sample(x, y, method)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%   method: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, p_value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('ks_two_sample', fields, ...
                                 {x, y}, method);
end
