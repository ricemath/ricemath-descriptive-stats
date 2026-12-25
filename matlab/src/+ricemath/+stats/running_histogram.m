classdef running_histogram < ricemath.stats.quantile_base
    % RUNNING_HISTOGRAM Running histogram with fixed bin edges, and the bin that holds a quantile.
    %
    %   h = ricemath.stats.running_histogram(edges)   edges: strictly increasing, at least 2.
    %   h.push_array(x)             adds a whole array; h.push_array_skipping(x) skips values
    %   that are not finite.
    %   h.merge(other)              adds the counts of another histogram with equal edges.
    %   c = h.counts()              the count of each bin.
    %   b = h.quantile_bins(q)      [lower upper] edges of the bin that holds the quantile q in
    %   [0, 1].
    % Errors: ricemath:stats:<kind name> with the field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    methods

        function self = running_histogram(edges)
            self@ricemath.stats.quantile_base('histogram_init', edges);
        end

        function value = counts(self)
            value = self.invoke('counts', zeros(1, 16, 'uint64'), []);
        end

        function value = quantile_bins(self, q)
            value = self.invoke('quantile', zeros(1, 16, 'uint64'), q);
        end

    end
end
