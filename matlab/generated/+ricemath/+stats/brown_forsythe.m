function varargout = brown_forsythe(values, sizes)
% BROWN_FORSYTHE Brown-Forsythe test (Levene about the median); work holds N values.
%   result = ricemath.stats.brown_forsythe(values, sizes)
% Inputs:
%   values: real numeric vector; copied before the call.
%   sizes: integer vector, non-negative; uint64 keeps exact counts.
%
% Outputs:
%   result: struct with the fields statistic, df1, df2, p; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df1', 'df2', 'p'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('brown_forsythe', fields, ...
                                 {values, sizes});
end
