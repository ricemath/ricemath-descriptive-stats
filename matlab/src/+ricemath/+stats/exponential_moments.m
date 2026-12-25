classdef exponential_moments < ricemath.stats.streaming_base
    % EXPONENTIALMOMENTS Exponentially weighted mean and variance.
    %   Values arrive one at a time; the object owns the state.
    %
    %   m = ricemath.stats.exponential_moments(alpha)
    %   m = ricemath.stats.exponential_moments(..., 'single') uses float precision.
    % Errors: ricemath:stats:<kind name> with the field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    methods

        function self = exponential_moments(alpha, varargin)
            use_single = ~isempty(varargin) && strcmp(varargin{1}, 'single');
            self@ricemath.stats.streaming_base('exponential_moments', use_single, alpha);
        end

        function self = push(self, x)
            self.invoke('push', zeros(1, 8, 'uint64'), x);
        end

        function self = push_array(self, data)
            self.invoke('push_array', zeros(1, 8, 'uint64'), data(:));
        end

        function value = count(self)
            value = self.invoke('count', zeros(1, 8, 'uint64'));
        end

        function value = mean(self)
            value = self.invoke('mean', zeros(1, 8, 'uint64'));
        end

        function value = variance(self)
            value = self.invoke('variance', zeros(1, 8, 'uint64'));
        end

        function value = standard_deviation(self)
            value = self.invoke('standard_deviation', zeros(1, 8, 'uint64'));
        end

        function words = state_words(self)
            words = self.state;
        end

    end
end
