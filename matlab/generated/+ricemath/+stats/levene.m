function varargout = levene(values, sizes, centre, trim)
% LEVENE Levene test; centre 0 mean, 1 median, 2 trimmed by trim; work holds N values.
%   result = ricemath.stats.levene(values, sizes, centre, trim)
% Inputs:
%   values: real numeric vector; copied before the call.
%   sizes: integer vector, non-negative; uint64 keeps exact counts.
%   centre: integer code; an array broadcasts and keeps its shape.
%   trim: real value, unitless; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, df1, df2, p; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df1', 'df2', 'p'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('levene', fields, ...
                                 {values, sizes}, centre, trim);
end
