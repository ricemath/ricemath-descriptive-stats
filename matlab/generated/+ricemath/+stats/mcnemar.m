function varargout = mcnemar(counts, exact)
% MCNEMAR Paired-count test of the discordant counts b and c; exact is 0 or 1.
%   result = ricemath.stats.mcnemar(counts, exact)
% Inputs:
%   counts: integer vector, non-negative; uint64 keeps exact counts.
%   exact: integer code; an array broadcasts and keeps its shape.
%
% Outputs:
%   result: struct with the fields statistic, p_value; a single input gives a single result.
%   [result, err]: return C error detail instead of throwing; err is [] on success.
% Errors:
%   ricemath:stats:<kind name> with the field and reason.
% Copyright (c) 2026 Kevin J. Rice
    fields = {'statistic', 'p_value'};
    [varargout{1:max(1, nargout)}] = ricemath_descriptive_stats_call('mcnemar', fields, ...
                                 {counts}, exact);
end
