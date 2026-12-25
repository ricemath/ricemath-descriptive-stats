function test_new_functions()
    % TEST_NEW_FUNCTIONS Compare the buffer functions with the reference rows of tests/data.
    %   Histogram rows use a relative tolerance of 1e-12; regression rows use the tolerance
    %   k eps scale that each row carries. The data files are read in place.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    histogram_rows(fullfile(root, 'tests', 'data', 'histogram.tsv'));
    regression_rows(fullfile(root, 'tests', 'data', 'regression.tsv'));
end

function rows = read_rows(path)
    lines = strsplit(fileread(path), "\n");
    lines = lines(~cellfun(@isempty, lines) & ~strncmp(lines, '#', 1));
    rows = cellfun(@(l) strsplit(l, "\t"), lines, 'UniformOutput', false);
end

function v = numbers(text)
    v = [];
    if ~strcmp(text, '-')
        v = str2double(strsplit(text, ','));
    end
end

function value = keyed(aux, name)
    parts = strsplit(aux, ';');
    value = '';
    for k = 1:numel(parts)
        if strncmp(parts{k}, [name '='], numel(name) + 1)
            value = parts{k}(numel(name) + 2:end);
        end
    end
end

function histogram_rows(path)
    names = {'histogram_counts', 'histogram_density', 'histogram_equal_counts', ...
             'histogram_equal_density', 'histogram_weighted', 'histogram_weighted_density'};
    seen = false(1, numel(names));
    rows = read_rows(path);
    for k = 1:numel(rows)
        f = rows{k};
        at = find(strcmp(f{1}, names));
        if isempty(at)
            continue
        end
        data = numbers(f{2});
        edges = numbers(keyed(f{3}, 'edges'));
        weights = numbers(keyed(f{3}, 'weights'));
        f_name = str2func(['ricemath.stats.' f{1}]);
        switch at
            case {1, 2}
                r = f_name(data, edges);
            case {3, 4}
                r = f_name(data, str2double(keyed(f{3}, 'lo')), str2double(keyed(f{3}, 'hi')), ...
                           str2double(keyed(f{3}, 'bins')));
            otherwise
                r = f_name(data, weights, edges);
        end
        if isstruct(r)
            r = cell2mat(struct2cell(r));
        end
        want = numbers(f{4});
        assert(numel(r) == numel(want), '%s length', f{1});
        assert(all(abs(r(:).' - want) <= 1e-12 * max(abs(want), 1)), '%s values', f{1});
        seen(at) = true;
    end
    assert(all(seen), 'every histogram function has rows');
end

function regression_rows(path)
    names = {'poly_fit', 'multi_fit', 'theil_sen'};
    seen = false(1, 3);
    failures = 0;
    rows = read_rows(path);
    for k = 1:numel(rows)
        f = rows{k};
        at = find(strcmp(f{1}, names));
        if isempty(at)
            continue
        end
        x = numbers(f{2});
        y = numbers(f{3});
        aux = numbers(strrep(f{4}, '|', ','));
        [result, err] = call(at, x, y, aux);
        if ~strcmp(f{5}, '-')
            assert(~isempty(err), '%s must fail with %s', f{1}, f{5});
            field = regexprep(f{5}, '^InvalidInput:', '');
            assert(strcmp(f{5}, 'NoValue') || strcmp(err.field, field), '%s field', f{1});
            failures = failures + 1;
            continue
        end
        if ~isempty(err)
            error('test_new_functions:row', '%s failed: %s', f{1}, err.message);
        end
        got = flat(result);
        parts = strsplit(f{6}, ';');
        assert(numel(got) == numel(parts), '%s length', f{1});
        for j = 1:numel(parts)
            p = strsplit(parts{j}, ':');
            tol = str2double(p{4}) * eps * str2double(p{3});
            assert(abs(got(j) - str2double(p{2})) <= tol, '%s %s', f{1}, p{1});
        end
        seen(at) = true;
    end
    assert(all(seen), 'every regression function has rows');
    assert(failures >= 5, 'invalid rows are replayed');
end

function [result, err] = call(at, x, y, aux)
    switch at
        case 1
            [result, err] = ricemath.stats.poly_fit(x, y, aux(1), aux(2));
        case 2
            [result, err] = ricemath.stats.multi_fit(aux(2:end), y, aux(1));
        otherwise
            [result, err] = ricemath.stats.theil_sen(x, y, aux(1));
    end
end

function v = flat(result)
    v = [];
    if isstruct(result)
        c = struct2cell(result);
        for k = 1:numel(c)
            v = [v; c{k}(:)]; %#ok<AGROW>
        end
        v = v.';
    end
end

%!test
%! % Given the reference rows, when each new function runs, then it equals the row.
%! test_new_functions();

%!test
%! % Given a bad edge list, when histogram_counts runs, then the error names edges.
%! [r, err] = ricemath.stats.histogram_counts([1 2 3], [2 1 0]);
%! assert(err.field, 'edges');
%! assert(isempty(r));

%!test
%! % Given a negative lag, when autocorrelation runs, then it throws a count error.
%! fail('ricemath.stats.autocorrelation_biased([1 2 3 4], -1)', 'not a non-negative integer');

%!test
%! % Given lags 0 to 3, when autocorrelation runs, then lag 0 is 1 and the column has 4 rows.
%! r = ricemath.stats.autocorrelation_biased([2 4 4 4 5 5 7 9], 3);
%! assert(r, [1; 0.40625; 0.125; 0.03125], 1e-15);
%! assert(ricemath.stats.autocovariance_biased([2 4 4 4 5 5 7 9], 0), 4, 1e-15);

%!test
%! % Given a single input, when a fit runs, then the fields are single.
%! r = ricemath.stats.theil_sen(single([1 2 3 4 5 6]), [2.5 4.5 6.5 8 10.5 12], 0.9);
%! assert(class(r.slope), 'single');
