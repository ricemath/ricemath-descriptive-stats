function test_samples()
    % TEST_SAMPLES Compare the sample tests and the limit functions with tests/fixtures.
    %   The tolerances are those of the Rust tests: 1e-12 for the exact law, 1e-8 for the
    %   Anderson-Darling law, 1e-13 for estimates and 1e-12 for p-values and interval ends.
    %   The fixture files are read in place.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    ecdf = read_rows(fullfile(root, 'tests', 'fixtures', 'ecdf_tests.tsv'));
    censored = read_rows(fullfile(root, 'tests', 'fixtures', 'censored.tsv'));
    ecdf_rows(ecdf);
    interval_rows(censored);
    group_rows(censored, 'km', @km_group);
    group_rows(censored, 'lr', @logrank_group);
    group_rows(censored, 'gk', @kendall_group);
    smoke();
    invalid_inputs();
end

function rows = read_rows(path)
    lines = strsplit(fileread(path), "\n");
    lines = lines(~cellfun(@isempty, lines) & ~strncmp(lines, '#', 1));
    rows = cellfun(@(l) strsplit(l, "\t", 'collapsedelimiters', false), lines, ...
                   'UniformOutput', false);
end

function rows = of_kind(all_rows, kind)
    rows = all_rows(cellfun(@(r) strcmp(r{1}, kind), all_rows));
end

function v = fraction(text)
    parts = strsplit(text, '/');
    v = str2double(parts{1});
    if numel(parts) == 2
        v = v / str2double(parts{2});
    end
end

function [values, flags] = limit_data(text)
    pairs = cellfun(@(p) str2double(strsplit(p, ':')), strsplit(text, ','), 'UniformOutput', false);
    values = cellfun(@(p) p(1), pairs);
    flags = cellfun(@(p) p(2), pairs);
end

function code = side(name)
    code = double(strncmp(name, 'left', 4));
end

function close_to(got, want, tol, what)
    assert(abs(got - want) <= tol * (1 + abs(want)), 'test_samples:value', ...
           '%s: got %.17g, want %.17g', what, got, want);
end

function ecdf_rows(all_rows)
    for r = of_kind(all_rows, 'ks_volume')
        row = r{1};
        close_to(1 - ricemath.stats.kolmogorov_exact_sf(str2double(row{2}), fraction(row{3})), ...
                 str2double(row{4}), 1e-12, 'ks_volume');
    end
    for r = of_kind(all_rows, 'ad_sf')
        row = r{1};
        copies = str2double(row{2});
        x = str2double(row{3});
        close_to(ricemath.stats.anderson_darling_sf(x, copies), str2double(row{4}), 1e-8, 'ad_sf');
        close_to(ricemath.stats.anderson_darling_sf_at(x, copies, 0.5), ...
                 str2double(row{4}), 1e-8, 'ad_sf_at');
    end
end

function interval_rows(all_rows)
    for r = of_kind(all_rows, 'iv')
        row = r{1};
        parts = strsplit(row{3}, '|');
        got = ricemath.stats.kaplan_meier_interval(str2double(row{4}), str2double(row{5}), ...
                                                   side(parts{1}), str2double(parts{2}));
        if strcmp(row{6}, 'low')
            close_to(got.lower, str2double(row{7}), 1e-12, 'interval low');
        else
            close_to(got.upper, str2double(row{7}), 1e-12, 'interval high');
        end
    end
end

function group_rows(all_rows, kind, check)
    keys = {};
    rows = of_kind(all_rows, kind);
    for k = 1:numel(rows)
        keys{end + 1} = [rows{k}{2} '|' rows{k}{3}];
    end
    for key = unique(keys)
        members = rows(strcmp(keys, key{1}));
        want = struct();
        for m = members
            want.(regexprep(m{1}{6}, '[\[\]]', '_')) = str2double(m{1}{7});
        end
        check(members{1}, want);
    end
end

function km_group(row, want)
    [values, flags] = limit_data(row{4});
    censoring = side(row{3});
    fit = ricemath.stats.kaplan_meier(values, flags, censoring);
    for k = 1:fit.steps
        close_to(fit.values(k), want.(sprintf('value_%d_', k - 1)), 1e-13, 'km value');
        close_to(fit.cdf(k), want.(sprintf('cdf_%d_', k - 1)), 1e-13, 'km cdf');
        close_to(fit.variance(k), want.(sprintf('var_%d_', k - 1)), 1e-13, 'km variance');
    end
    close_to(fit.below_first, want.below, 1e-13, 'km below');
    mean_fit = ricemath.stats.kaplan_meier_mean(values, flags, censoring);
    close_to(mean_fit.mean, want.mean, 1e-13, 'km mean');
    close_to(mean_fit.variance, want.mean_var, 1e-13, 'km mean variance');
    assert(mean_fit.restricted == want.restricted);
    single_fit = ricemath.stats.kaplan_meier(single(values), flags, censoring);
    assert(isa(single_fit.cdf, 'single') && single_fit.steps == fit.steps);
end

function logrank_group(row, want)
    [x, xd] = limit_data(row{4});
    [y, yd] = limit_data(row{5});
    weight = double(~isempty(regexp(row{3}, 'gehan$', 'once')));
    got = ricemath.stats.logrank_test(x, xd, y, yd, side(row{3}), weight, 0);
    close_to(got.score, want.score, 1e-13, 'logrank score');
    close_to(got.variance, want.variance, 1e-13, 'logrank variance');
    close_to(got.statistic, want.statistic, 1e-13, 'logrank statistic');
    close_to(got.p_value, want.p_two, 1e-12, 'logrank p');
    [~, err] = ricemath.stats.logrank_test(x, [2, xd(2:end)], y, yd, 0, 0, 0);
    assert(strcmp(err.field, 'x_detected'));
end

function kendall_group(row, want)
    [x, xd] = limit_data(row{4});
    [y, yd] = limit_data(row{5});
    parts = strsplit(row{3}, '|');
    got = ricemath.stats.generalized_kendall(x, xd, y, yd, side(parts{1}), side(parts{2}), 0);
    close_to(got.tau, want.tau, 1e-13, 'kendall tau');
    close_to(got.score, want.score, 1e-13, 'kendall score');
    close_to(got.variance, want.variance, 1e-13, 'kendall variance');
    close_to(got.p_value, want.p_two, 1e-12, 'kendall p');
end

function smoke()
    a = [1 2 2.5];
    b = [3 4 0.5 2.2];
    for method = 0:1
        r = ricemath.stats.ks_two_sample(a, b, method);
        assert(r.p_value > 0 && r.p_value <= 1);
    end
    r = ricemath.stats.kuiper_two_sample(a, b);
    assert(r.statistic > 0);
    cdf = [0.1 0.4 0.8 0.95];
    r = ricemath.stats.kuiper_one_sample(cdf);
    assert(r.statistic > 0);
    r = ricemath.stats.anderson_darling_one_sample(cdf);
    assert(r.p_value > 0);
    r = ricemath.stats.ks_one_sample(cdf, 0);
    assert(r.statistic > 0);
    assert(isequal(cdf, [0.1 0.4 0.8 0.95]));
    r = ricemath.stats.anderson_darling_k_sample([1 2 3.5 4 5 0.2 6], [3 4]);
    assert(r.variance > 0);
    assert(ricemath.stats.kolmogorov_sf(1) > 0);
    assert(ricemath.stats.kuiper_sf(single(1)) > 0);
    assert(ricemath.stats.kaplan_meier_at([1 2], [0.2 0.5], 1.5, 0) == 0.2);
    assert(ricemath.stats.kaplan_meier_quantile([1 2], [0.2 0.5], 0.3, 0) > 0);
end

function invalid_inputs()
    calls = {@() ricemath.stats.kolmogorov_sf(-1), ...
             @() ricemath.stats.ks_two_sample(1, 2, 9), ...
             @() ricemath.stats.kaplan_meier_interval(0.4, 0.02, 7, 0.5), ...
             @() ricemath.stats.kaplan_meier(1, 2, 0)};
    for k = 1:numel(calls)
        failed = false;
        try
            calls{k}();
        catch err
            failed = strcmp(err.identifier, 'ricemath:stats:invalid_input');
        end
        assert(failed, 'test_samples:invalid', 'invalid input %d did not raise invalid_input', k);
    end
end
