classdef running_covariance < ricemath.stats.streaming_base
    % RUNNINGCOVARIANCE Running covariance, correlation and line of pairs.
    %   Values arrive one at a time; the object owns the state.
    %
    %   m = ricemath.stats.running_covariance()
    %   m = ricemath.stats.running_covariance(..., 'single') uses float precision.
    % Errors: ricemath:stats:<kind name> with the field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    methods

        function self = running_covariance(varargin)
            use_single = ~isempty(varargin) && strcmp(varargin{1}, 'single');
            self@ricemath.stats.streaming_base('running_covariance', use_single);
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

        function value = covariance(self)
            value = self.invoke('covariance', zeros(1, 8, 'uint64'));
        end

        function value = correlation(self)
            value = self.invoke('correlation', zeros(1, 8, 'uint64'));
        end

        function value = slope(self)
            value = self.invoke('slope', zeros(1, 8, 'uint64'));
        end

        function value = intercept(self)
            value = self.invoke('intercept', zeros(1, 8, 'uint64'));
        end

        function words = state_words(self)
            words = self.state;
        end

    end
end
