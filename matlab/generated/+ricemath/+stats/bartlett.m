function varargout = bartlett(values, sizes)
% BARTLETT Bartlett test of equal variances.
%   result = ricemath.stats.bartlett(values, sizes)
% Inputs:
%   values: real numeric vector; copied before the call.
%   sizes: integer vector, non-negative; uint64 keeps exact counts.
%
% Outputs:
%   result: struct with the fields statistic, df, p; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'df', 'p'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('bartlett', fields, ...
                                 {values, sizes});
end
