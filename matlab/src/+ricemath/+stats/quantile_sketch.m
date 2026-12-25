classdef quantile_sketch < ricemath.stats.quantile_base
    % QUANTILE_SKETCH Running quantiles of a stream with a relative error.
    %
    %   s = ricemath.stats.quantile_sketch(relative_error, min_abs, length)
    %   relative_error in (0, 1); min_abs is the smallest absolute value above 0; length is the
    %   number of buckets.
    %   s.push_array(x)             adds a whole array; s.push_array_skipping(x) skips values
    %   that are not finite.
    %   s.merge(other)              joins a sketch with equal settings.
    %   [v, holds] = s.quantile(q)  the quantile q in [0, 1], and 1 when the error bound holds
    %   for it.
    % Errors: ricemath:stats:<kind name> with the field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    methods

        function self = quantile_sketch(relative_error, min_abs, buckets)
            self@ricemath.stats.quantile_base('sketch_init', [relative_error, min_abs, buckets]);
        end

        function [value, holds] = quantile(self, q)
            result = self.invoke('quantile', zeros(1, 16, 'uint64'), q);
            value = result(1);
            holds = result(2) == 1;
        end

    end
end
