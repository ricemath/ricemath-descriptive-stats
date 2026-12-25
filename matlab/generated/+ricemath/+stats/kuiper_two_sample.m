function varargout = kuiper_two_sample(x, y)
% KUIPER_TWO_SAMPLE Kuiper two-sample test: statistic and p-value.
%   result = ricemath.stats.kuiper_two_sample(x, y)
% Inputs:
%   x: real numeric vector; copied before the call.
%   y: real numeric vector; copied before the call.
%
% Outputs:
%   result: struct with the fields statistic, p_value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('kuiper_two_sample', fields, ...
                                 {x, y});
end
