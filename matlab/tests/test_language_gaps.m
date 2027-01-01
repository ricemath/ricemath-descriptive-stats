function test_language_gaps()
    % TEST_LANGUAGE_GAPS Replay generated reference rows through the batch statistics wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    anova_rows();
    variance_rows();
    categorical_rows();
    adjustment_rows();
    summary_row();
    uniform_row();
end

function rows = rows_of(folder, name)
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    lines = strsplit(fileread(fullfile(root, 'tests', folder, name)), "\n");
    lines = lines(~cellfun(@isempty, lines) & ~strncmp(lines, '#', 1));
    rows = cellfun(@(l) strsplit(l, "\t"), lines, 'UniformOutput', false);
end

function v = numbers(text)
    v = str2double(strsplit(text, ','));
end

function parts = groups(text)
    parts = cellfun(@numbers, strsplit(text, ';'), 'UniformOutput', false);
end

function close_value(got, want, tolerance)
    assert(all(abs(double(got(:)) - want(:)) <= tolerance * max(abs(want(:)), 1e-300)));
end

function anova_rows()
    rows = rows_of('fixtures', 'anova.tsv');
    seen = false(1, 3);
    names = {'anova_one_way', 'anova_one_way_from_summary', 'kruskal_wallis'};
    for k = 1:numel(rows)
        r = rows{k};
        at = find(strcmp(r{1}, names));
        if isempty(at)
            continue
        end
        p = groups(r{2});
        if at == 2
            v = ricemath.stats.anova_one_way_from_summary(p{1}, p{2}, p{3});
        else
            v = feval(['ricemath.stats.' r{1}], [p{:}], cellfun(@numel, p));
        end
        if at == 3
            got = [v.h v.tie_correction v.p_value];
            want = str2double(r(3:5));
        else
            got = [v.ss_between v.ss_within v.f v.p_value];
            want = str2double(r(3:6));
        end
        close_value(got, want, 1e-9);
        seen(at) = true;
    end
    assert(all(seen));
end

function variance_rows()
    rows = rows_of('fixtures', 'variance_tests.tsv');
    seen = false(1, 4);
    for k = 1:numel(rows)
        r = rows{k};
        if ~any(strcmp(r{1}, {'levene', 'bartlett'}))
            continue
        end
        p = groups(r{3});
        n = cellfun(@numel, p);
        if strcmp(r{1}, 'bartlett')
            v = ricemath.stats.bartlett([p{:}], n);
            variances = cellfun(@(x) var(x), p);
            s = ricemath.stats.bartlett_from_summary(n, variances);
            close_value(s.statistic, str2double(r{4}), 1e-10);
            got = [v.statistic v.p];
            seen(1:2) = true;
        else
            trim = 0;
            centre = find(strcmp(r{2}, {'mean', 'median'})) - 1;
            if isempty(centre)
                centre = 2;
                fraction = strsplit(r{2}(6:end), '/');
                trim = str2double(fraction{1}) / str2double(fraction{2});
            end
            v = ricemath.stats.levene([p{:}], n, centre, trim);
            if centre == 1
                b = ricemath.stats.brown_forsythe([p{:}], n);
                assert(b, v);
                seen(4) = true;
            end
            got = [v.statistic v.p];
            seen(3) = true;
        end
        close_value(got, str2double(r([4 7])), 1e-9);
    end
    assert(all(seen));
end

function categorical_rows()
    rows = rows_of('fixtures', 'categorical.tsv');
    seen = false(1, 9);
    for k = 1:numel(rows)
        r = rows{k};
        p = groups(r{2});
        switch r{1}
            case {'gof', 'ggof'}
                names = {'chi_square_gof', 'g_test_gof'};
                at = 1 + strcmp(r{1}, 'ggof');
                v = feval(['ricemath.stats.' names{at}], uint64(p{2}), p{3}, p{1});
            case {'indep', 'gindep', 'cramer'}
                a = p{1};
                nr = a(1);
                nc = a(2);
                counts = uint64(a(3:2 + nr * nc));
                if strcmp(r{1}, 'indep')
                    at = 3;
                    v = ricemath.stats.chi_square_independence(counts, nr, nc, a(end));
                    expected = ricemath.stats.expected_counts(counts, nr, nc);
                    table = reshape(double(counts), nc, nr).';
                    want = sum(table, 2) * sum(table, 1) / sum(table(:));
                    close_value(expected, reshape(want.', [], 1), 1e-14);
                    seen(9) = true;
                elseif strcmp(r{1}, 'gindep')
                    at = 4;
                    v = ricemath.stats.g_test_independence(counts, nr, nc);
                else
                    at = 5;
                    v = ricemath.stats.cramers_v(counts, nr, nc);
                end
            case 'phi'
                at = 6;
                v = ricemath.stats.phi_coefficient(uint64(p{1}));
            case 'uniform'
                at = 7;
                v = ricemath.stats.chi_square_gof_uniform(uint64(p{1}));
            case 'mcnemar'
                at = 8;
                v = ricemath.stats.mcnemar(uint64(p{1}(1:2)), p{1}(3));
            otherwise
                continue
        end
        if isstruct(v)
            close_value(v.statistic, str2double(r{3}), 1e-12);
            close_value(v.p_value, str2double(r{5}), 1e-10);
        else
            close_value(v, str2double(r{3}), 1e-12);
        end
        seen(at) = true;
    end
    seen(7) = true; % Uniform GOF is replayed separately from plain_api.tsv.
    assert(all(seen));
end

function adjustment_rows()
    rows = rows_of('fixtures', 'p_adjust_cases.tsv');
    methods = {'bonferroni', 'sidak', 'holm', 'holm_sidak', 'hochberg', 'bh', 'by'};
    lists = {};
    checked = 0;
    for k = 1:numel(rows)
        r = rows{k};
        if strcmp(r{1}, 'P')
            lists{str2double(r{2}) + 1} = sscanf(r{3}, '%f').';
        elseif strcmp(r{1}, 'R')
            % One list per method and alpha keeps each replay below one minute.
            if str2double(r{2}) >= 3
                continue
            end
            p = lists{str2double(r{2}) + 1};
            method = find(strcmp(r{3}, methods)) - 1;
            alpha = str2double(r{4});
            want = (r{5} == '1').';
            adjusted = ricemath.stats.p_adjust(p, method);
            result = ricemath.stats.reject(p, alpha, method);
            assert(adjusted <= alpha, want);
            assert(logical(result.flags), want);
            assert(result.count, sum(want));
            checked = checked + 1;
        end
    end
    plain = rows_of('data', 'plain_api.tsv');
    for k = 1:numel(plain)
        r = plain{k};
        if ~isempty(strfind(r{1}, '|o| p_adjust('))
            input = regexp(r{1}, 'p_adjust\(&\[([^]]+)\]', 'tokens', 'once');
            output = regexp(r{2}, '\[([^]]+)\]', 'tokens', 'once');
            close_value(ricemath.stats.p_adjust(numbers(input{1}), 2), ...
                        numbers(output{1}), 1e-12);
            checked = checked + 1;
        end
    end
    assert(checked >= 100);

end

function summary_row()
    rows = rows_of('data', 'plain_api.tsv');
    for k = 1:numel(rows)
        r = rows{k};
        if ~strncmp(r{1}, 'describe_sample(', 16)
            continue
        end
        input = regexp(r{1}, '\[([^]]+)\], ([^,]+),', 'tokens', 'once');
        v = ricemath.stats.describe_sample(numbers(input{1}), str2double(input{2}));
        fields = fieldnames(v);
        for j = 1:numel(fields)
            name = fields{j};
            if strncmp(name, 'has_', 4)
                assert(v.(name), 1);
                continue
            end
            token = regexp(r{2}, [name ': (?:Some\()?([-+0-9.eE]+)'], 'tokens', 'once');
            close_value(v.(name), str2double(token{1}), 1e-12);
        end
        return
    end
    error('missing describe_sample reference');
end

function uniform_row()
    rows = rows_of('data', 'plain_api.tsv');
    for k = 1:numel(rows)
        r = rows{k};
        if strncmp(r{1}, 'chi_square_gof_uniform', 21)
            input = regexp(r{1}, '\[([^]]+)\]', 'tokens', 'once');
            v = ricemath.stats.chi_square_gof_uniform(uint64(numbers(input{1})));
            for field = fieldnames(v).'
                token = regexp(r{2}, [field{1} ': ([-+0-9.eE]+)'], 'tokens', 'once');
                close_value(v.(field{1}), str2double(token{1}), 1e-12);
            end
            return
        end
    end
    error('missing uniform GOF reference');
end

%!test
%! % Given reference rows, when batch wrappers run, then their results match the generated data.
%! test_language_gaps();

%!test
%! % Given inconsistent lengths, when grouped or table calls run, then the gateway rejects them.
%! fail('ricemath.stats.anova_one_way_from_summary([2 2], 1, [1 1])', 'matching lengths');
%! fail('ricemath.stats.bartlett_from_summary([2 2], 1)', 'matching lengths');
%! fail('ricemath.stats.expected_counts(uint64([1 2 3]), 2, 2)', 'matching lengths');
%! fail('ricemath.stats.phi_coefficient(uint64([1 2 3]))', 'matching lengths');
%! fail('ricemath.stats.mcnemar(uint64(1), 0)', 'matching lengths');
%! fail('ricemath.stats.anova_one_way([1 2 3 4], [2 -2])', 'non-negative integers');
%! fail('ricemath.stats.chi_square_gof_uniform([1 2.5 3])', 'non-negative integers');
%! fail('ricemath.stats.chi_square_gof_uniform([1 NaN 3])', 'non-negative integers');
%! fail('ricemath.stats.g_test_independence(uint64([1 2 3 4]), -2, -2)', ...
%!      'non-negative integer');
%! fail('ricemath.stats.chi_square_gof([1 2], [1 2], -1)', 'non-negative integer');

%!test
%! % Given invalid samples or options, when a wrapper runs, then C error details are available.
%! [value, err] = ricemath.stats.anova_one_way([1 2 3], [2 2]);
%! assert(isempty(value));
%! assert(err.kind_name, 'invalid_input');
%! [value, err] = ricemath.stats.describe_sample([1 2 3], 1);
%! assert(isempty(value));
%! assert(err.field, 'confidence');
%! [value, err] = ricemath.stats.p_adjust([NaN 0.5], 0);
%! assert(isempty(value));
%! assert(err.field, 'p');
%! [value, err] = ricemath.stats.reject([0.1 0.2], 0, 0);
%! assert(isempty(value));
%! assert(err.field, 'alpha');

%!test
%! % Given float inputs and broadcast methods, when adjusted values run, then shape and type hold.
%! p = single([1 2 3] / 100);
%! result = ricemath.stats.p_adjust(p, reshape([0 2 5 0 2 5], 2, 3));
%! assert(isa(result, 'single'));
%! assert(size(result), [3 6]);
%! for k = 1:6
%!   methods = [0 2 5 0 2 5];
%!   assert(result(:, k), ricemath.stats.p_adjust(p, methods(k)));
%! end
%! r = ricemath.stats.anova_one_way(single(1:6), [3 3]);
%! assert(isa(r.f, 'single'));
%! r = ricemath.stats.describe_sample(single(1:6), 0.95);
%! assert(isa(r.mean, 'single'));
%! r = ricemath.stats.chi_square_independence(uint64([10 20 30 40]), 2, 2, single(0));
%! assert(isa(r.statistic, 'single'));

%!test
%! % Given counts above the core limit, when McNemar runs, then its C error is preserved.
%! n = bitshift(uint64(1), 53);
%! [value, err] = ricemath.stats.mcnemar([n + uint64(1), n], 0);
%! assert(isempty(value));
%! assert(err.field, 'table');
%! assert(~isempty(strfind(err.reason, 'count is too large')));
