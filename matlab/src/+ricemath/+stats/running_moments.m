classdef running_moments < ricemath.stats.streaming_base
    % RUNNINGMOMENTS Running mean, variance, skewness, kurtosis, minimum and maximum.
    %   Values arrive one at a time; the object owns the state.
    %
    %   m = ricemath.stats.running_moments()
    %   m = ricemath.stats.running_moments(..., 'single') uses float precision.
    % Errors: ricemath:stats:<kind name> with the field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    methods

        function self = running_moments(varargin)
            use_single = ~isempty(varargin) && strcmp(varargin{1}, 'single');
            self@ricemath.stats.streaming_base('running_moments', use_single);
        end

        function self = push(self, x)
            self.invoke('push', zeros(1, 8, 'uint64'), x);
        end

        function self = push_array(self, data)
            self.invoke('push_array', zeros(1, 8, 'uint64'), data(:));
        end

        function self = merge(self, other)
            self.invoke('merge', other.state_words(), []);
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

        function value = variance_population(self)
            value = self.invoke('variance_population', zeros(1, 8, 'uint64'));
        end

        function value = standard_deviation(self)
            value = self.invoke('standard_deviation', zeros(1, 8, 'uint64'));
        end

        function value = standard_error(self)
            value = self.invoke('standard_error', zeros(1, 8, 'uint64'));
        end

        function value = min(self)
            value = self.invoke('min', zeros(1, 8, 'uint64'));
        end

        function value = max(self)
            value = self.invoke('max', zeros(1, 8, 'uint64'));
        end

        function value = skewness(self, bias)
            value = self.invoke('skewness', zeros(1, 8, 'uint64'), bias);
        end

        function value = kurtosis(self, bias)
            value = self.invoke('kurtosis', zeros(1, 8, 'uint64'), bias);
        end

        function words = state_words(self)
            words = self.state;
        end

    end
end
