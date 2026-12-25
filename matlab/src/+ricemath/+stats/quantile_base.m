classdef quantile_base < handle
    % QUANTILE_BASE Shared state and call of the running histogram and the quantile sketch.
    %
    % The state is a row of 16 uint64 words and the buffers are kept by the MEX file; the object
    % owns both.
    % Copyright (c) 2026 Kevin J. Rice
    properties (Access = protected)
        state
        bufs
    end
    methods (Access = protected)

        function self = quantile_base(command, first)
            self.state = zeros(1, 16, 'uint64');
            self.bufs = zeros(1, 4, 'uint64');
            self.invoke(command, zeros(1, 16, 'uint64'), double(first(:)).');
        end

        function value = invoke(self, command, other, first)
            % INVOKE Call one command; a C error becomes an error with the id ricemath:stats:<kind>.
            argument = double(first(:)).';
            [new_state, value, err, new_bufs] = ricemath_quantiles_mex(command, self.state, ...
                                                                       other, self.bufs, argument);
            if ~isempty(err)
                error(['ricemath:stats:' err.kind_name], '%s: %s', err.field, err.reason);
            end
            self.state = new_state;
            self.bufs = new_bufs;
        end

    end
    methods

        function self = push_array(self, x)
            % PUSH_ARRAY Add a whole array with one call; a value that is not finite is an error.
            self.invoke('push', zeros(1, 16, 'uint64'), x);
        end

        function skipped = push_array_skipping(self, x)
            % PUSH_ARRAY_SKIPPING Add the finite values and return the number of values skipped.
            skipped = self.invoke('push_skipping', zeros(1, 16, 'uint64'), x);
        end

        function self = merge(self, other)
            % MERGE Add the counts of another object of the same kind and settings.
            self.invoke('merge', other.state_words(), []);
        end

        function words = state_words(self)
            words = self.state;
        end

        function delete(self)
            % DELETE Free the buffers.
            if any(self.bufs)
                none = zeros(1, 16, 'uint64');
                [~, ~, ~, ~] = ricemath_quantiles_mex('release', self.state, none, self.bufs, []);
                self.bufs = zeros(1, 4, 'uint64');
            end
        end

    end
end
