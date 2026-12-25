classdef streaming_base < handle
    % STREAMINGBASE Shared state and call of the running statistics classes.
    %
    % The state is a row of 8 uint64 words that the object owns (a C struct of 64 bytes).
    % Copyright (c) 2026 Kevin J. Rice
    properties (Access = protected)
        state
        prefix
        suffix
    end
    methods (Access = protected)

        function self = streaming_base(prefix, use_single, varargin)
            self.prefix = prefix;
            self.suffix = '';
            if use_single
                self.suffix = '_f32';
            end
            self.state = zeros(1, 8, 'uint64');
            self.invoke('init', zeros(1, 8, 'uint64'), varargin{:});
        end

        function value = invoke(self, method, other, first, second)
            % INVOKE Call one export; a C error becomes an error with the id ricemath:stats:<kind>.
            if nargin < 4
                first = [];
            end
            if nargin < 5
                second = [];
            end
            name = [self.prefix '_' method self.suffix];
            [new_state, value, err] = ricemath_streaming_mex(name, self.state, other, ...
                                                             double(first), double(second));
            if ~isempty(err)
                error(['ricemath:stats:' err.kind_name], '%s: %s', err.field, err.reason);
            end
            self.state = new_state;
        end

    end
end
