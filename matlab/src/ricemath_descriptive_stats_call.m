function [result, err] = ricemath_descriptive_stats_call(name, fields, table, varargin)
    % RICEMATH_STATS_CALL Call one function of the C library through the MEX gateway.
    %
    %   result = ricemath_descriptive_stats_call(name, fields, table, scalar1, scalar2, ...)
    %
    % Inputs:
    %   name: character vector, the Rust function name.
    %   fields: cell array of result field names; empty for a plain value.
    %   table: count matrix, cell array of slice vectors, or [] with neither.
    %   scalarN: real numeric arrays; they broadcast and the result keeps their shape.
    %
    % Outputs:
    %   result: array or struct of arrays; single when an input is single.
    %   err: C error detail, or [] on success; requesting it suppresses C status throws.
    %
    % Errors:
    %   ricemath:stats:<kind name> with the field and reason of the C error detail.
    %
    % Copyright (c) 2026 Kevin J. Rice
    vectors = iscell(table);
    use_single = isa(table, 'single');
    if vectors
        [table, use_single] = vector_inputs(table);
    end
    [scalars, shape, use_single] = scalar_inputs(varargin, use_single);
    if ~vectors
        table = table_bits(table);
    end
    [out, err] = ricemath_descriptive_stats_mex('call', name, double(use_single), table, scalars);
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ' err.field ': ' err.reason];
        else
            err.message = [strrep(err.kind_name, '_', ' ') ': ' err.reason];
        end
        result = [];
        if nargout < 2
            error(['ricemath:stats:' err.kind_name], '%s', err.message);
        end
        return
    end
    % Match the native fixture replay's canonical NaN representation.
    out(isnan(out)) = NaN;
    if vectors && any(strcmp(name, {'sort_values', 'rank'}))
        shape = [numel(table{1}) prod(shape)];
    end
    if use_single
        out = single(out);
    end
    if any(cellfun(@(f) f(end) == '*', fields))
        result = grouped(out, fields, shape);
    elseif isempty(fields) && numel(out) ~= prod(shape)
        result = reshape(out, [size(out, 1) prod(shape)]);
    elseif isempty(fields)
        result = reshape(out, shape);
    else
        result = cell2struct(cellfun(@(r) reshape(r, shape), num2cell(out, 2), ...
                                     'UniformOutput', false), fields(:), 1);
    end
end

function result = grouped(out, fields, shape)
    % Split one column of values: a field with a star takes an equal share of the rows left.
    starred = cellfun(@(f) f(end) == '*', fields);
    width = (size(out, 1) - sum(~starred)) / sum(starred);
    row = 0;
    result = struct();
    for k = 1:numel(fields)
        name = strrep(fields{k}, '*', '');
        count = 1 + (width - 1) * starred(k);
        part = out(row + (1:count), :);
        if count == 1
            part = reshape(part, shape);
        end
        result.(name) = part;
        row = row + count;
    end
end

function bad_input(text)
    error('ricemath:stats:invalid_input', text);
end

function bits = table_bits(table)
    bits = zeros(1, 0, 'uint64');
    if ~isempty(table)
        rows = table.';
        if ~isnumeric(table) || ~isequal(size(table), [2 2])
            bad_input('the table must be a 2 by 2 matrix');
        elseif ~isinteger(rows) && any(~isfinite(rows(:)) | rows(:) < 0 | rows(:) ~= fix(rows(:)))
            bad_input('table counts must be non-negative integers');
        end
        bits = uint64(rows(:).');
    end
end

function [table, use_single] = vector_inputs(table)
    use_single = false;
    for k = 1:numel(table)
        a = table{k};
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a) || ...
                (~isempty(a) && ~isvector(a))
            bad_input('slice inputs must be real numeric vectors');
        end
        use_single = use_single || isa(a, 'single');
        if isinteger(a) && all(a(:) >= 0)
            table{k} = full(uint64(a(:)));
        elseif isinteger(a) && any(a(:) < 0)
            bad_input('integer slice inputs must be non-negative');
        else
            table{k} = full(double(a(:)));
        end
    end
end

function [scalars, shape, use_single] = scalar_inputs(args, use_single)
    shape = [1 1];
    for k = 1:numel(args)
        a = args{k};
        use_single = use_single || isa(a, 'single');
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a)
            bad_input('every input must be a real numeric array');
        elseif numel(a) ~= 1 && isequal(shape, [1 1])
            shape = size(a);
        elseif numel(a) ~= 1 && ~isequal(shape, size(a))
            bad_input('the input sizes do not broadcast');
        end
    end
    scalars = zeros(numel(args), prod(shape));
    for k = 1:numel(args)
        scalars(k, :) = double(args{k}(:)).';
    end
end
