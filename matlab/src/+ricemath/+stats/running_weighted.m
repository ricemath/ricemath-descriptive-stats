classdef running_weighted < ricemath.stats.streaming_base
    % RUNNINGWEIGHTED Running weighted mean and variance.
    %   Values arrive one at a time; the object owns the state.
    %
    %   m = ricemath.stats.running_weighted()
    %   m = ricemath.stats.running_weighted(..., 'single') uses float precision.
    % Errors: ricemath:stats:<kind name> with the field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    methods

        function self = running_weighted(varargin)
            use_single = ~isempty(varargin) && strcmp(varargin{1}, 'single');
            self@ricemath.stats.streaming_base('running_weighted', use_single);
        end

        function self = push(self, x, y)
            self.invoke('push', zeros(1, 8, 'uint64'), [x; y]);
        end

        function self = push_array(self, x, y)
            self.invoke('push_array', zeros(1, 8, 'uint64'), x(:), y(:));
        end

        function self = merge(self, other)
            self.invoke('merge', other.state_words(), []);
        end

        function value = count(self)
            value = self.invoke('count', zeros(1, 8, 'uint64'));
        end

        function value = sum_of_weights(self)
            value = self.invoke('sum_of_weights', zeros(1, 8, 'uint64'));
        end

        function value = mean(self)
            value = self.invoke('mean', zeros(1, 8, 'uint64'));
        end

        function value = variance(self)
            value = self.invoke('variance', zeros(1, 8, 'uint64'));
        end

        function words = state_words(self)
            words = self.state;
        end

    end
end
