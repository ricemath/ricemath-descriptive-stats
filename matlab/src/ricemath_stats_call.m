function result = ricemath_stats_call(name, fields, table, varargin)
    % RICEMATH_STATS_CALL Call one function of the C library through the MEX gateway.
    %
    %   result = ricemath_stats_call(name, fields, table, scalar1, scalar2, ...)
    %
    % Inputs:
    %   name: character vector, the Rust function name.
    %   fields: cell array of result field names; empty for a plain value.
    %   table: 2 by 2 matrix of counts, or [] when the function takes none.
    %   scalarN: real numeric arrays; they broadcast and the result keeps their shape.
    %
    % Outputs:
    %   result: array or struct of arrays; single when an input is single.
    %
    % Errors:
    %   ricemath:stats:<kind name> with the field and reason of the C error detail.
    %
    % Copyright (c) 2026 Kevin J. Rice
    use_single = isa(table, 'single');
    shape = [1 1];
    for k = 1:numel(varargin)
        a = varargin{k};
        check_real(a);
        use_single = use_single || isa(a, 'single');
        if numel(a) ~= 1
            shape = check_shape(shape, size(a));
        end
    end
    scalars = zeros(numel(varargin), prod(shape));
    for k = 1:numel(varargin)
        scalars(k, :) = double(varargin{k}(:)).';
    end
    out = ricemath_stats_mex('call', name, double(use_single), table_bits(table), scalars);
    if use_single
        out = single(out);
    end
    if isempty(fields)
        result = reshape(out, shape);
    else
        result = struct();
        for k = 1:numel(fields)
            result.(fields{k}) = reshape(out(k, :), shape);
        end
    end
end

function check_real(a)
    if ~(isnumeric(a) || islogical(a)) || ~isreal(a)
        error('ricemath:stats:invalid_input', 'every input must be a real numeric array');
    end
end

function shape = check_shape(shape, found)
    if isequal(shape, [1 1])
        shape = found;
    elseif ~isequal(shape, found)
        error('ricemath:stats:invalid_input', 'the input sizes do not broadcast');
    end
end

function bits = table_bits(table)
    bits = zeros(1, 0, 'uint64');
    if isempty(table)
        return
    end
    check_real(table);
    if ~isequal(size(table), [2 2])
        error('ricemath:stats:invalid_input', 'the table must be a 2 by 2 matrix');
    end
    rows = table.';
    if ~isinteger(rows) && any(~isfinite(rows(:)) | rows(:) < 0 | rows(:) ~= fix(rows(:)))
        error('ricemath:stats:invalid_input', 'table counts must be non-negative integers');
    end
    bits = uint64(rows(:).');
end
