function test_replay()
    % TEST_REPLAY Replay every native fixture row through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_STATS_RESULTS');
    assert(~isempty(path), 'RICEMATH_STATS_RESULTS must name the native fixture results');
    names = {'pearson_test', 'spearman_test', 'pearson', 'spearman', 'kendall_tau_b', ...
             'kendall_tau_b_merge', 'fisher_exact', 'fisher_conditional_odds_ratio', ...
             'fisher_odds_ratio_interval', 'mann_whitney', 'mean', 'variance', 'skewness', ...
             'kurtosis', 'weighted_mean', 'weighted_variance', 'weighted_variance_frequency', ...
             'weighted_variance_reliability', 'sort_values', 'median', 'rank', 'trimmed_mean', ...
             'winsorized_mean', 'hodges_lehmann', 'hodges_lehmann_shift', 'quantile', ...
             'quantile_sorted', 'iqr', 'weighted_quantile', 'weighted_quantile_sorted', ...
             'weighted_median', 'mad', 'mad_normal', 'sn', 'qn', 'wilcoxon'};
    counts = [1 1 0 0 0 0 1 0 2 3 0 1 1 1 0 0 0 0 0 0 1 1 1 0 0 2 2 1 1 1 0 0 0 0 0 4];
    fid = fopen(path, 'r');
    assert(fid >= 0, 'cannot open RICEMATH_STATS_RESULTS');
    cleanup = onCleanup(@() fclose(fid));
    data = textscan(fid, '%s', 'Delimiter', '\n', 'Whitespace', '');
    lines = data{1};
    seen = false(2, numel(names));
    differences = 0;
    errors = 0;
    rows = 0;
    listed_rows = 0;
    for k = 1:numel(lines) - 1
        row = strsplit(lines{k}, '\t');
        assert(numel(row) == 8 && strcmp(row{1}, 'R'), 'invalid R line %d', k);
        n = str2double(row{3}) + 1;
        if n > numel(names)
            listed_rows = listed_rows + 1;
            continue  % later functions are replayed by test_new_functions and the other tests
        end
        ty = 1 + strcmp(row{2}, 'f32');
        seen(ty, n) = true;
        rows = rows + 1;
        try
            inputs = arguments_for(row, counts(n), n);
            [result, err] = feval(['ricemath.stats.' names{n}], inputs{:});
            matches = same_result(result, err, row);
            errors = errors + ~isempty(err);
        catch err
            matches = false;
        end
        if ~matches
            differences = differences + 1;
            if differences <= 10
                fprintf('replay difference: line %d, %s, %s\n', k, names{n}, row{4});
            end
        end
    end
    fprintf('MATLAB replay: %d rows, %d errors, %d differences\n', rows, errors, differences);
    assert(strcmp(lines{end}, sprintf('END %d', rows + listed_rows)), 'END count differs');
    check_catalog(names);
    assert(all(seen(:)), 'a bound function or precision has no fixture row');
    assert(differences == 0, '%d fixture differences', differences);
end

function check_catalog(names)
    bound = ricemath_descriptive_stats_mex('functions');
    % These bound functions are replayed from tests/data by the other languages; here they are
    % only listed, so that a change of the gateway catalog is noticed.
    listed = {'linear_fit', 'linear_fit_weighted', 'linear_fit_origin', 'linear_band', ...
              'bin_width_sturges', 'bin_width_scott', 'bin_width_freedman_diaconis', ...
              'bandwidth_scott', 'bandwidth_silverman', 'kde_gaussian', 'kde_gaussian_cdf', ...
              'ljung_box', 'autocovariance_biased', 'autocovariance_unbiased', ...
              'autocorrelation_biased', 'autocorrelation_unbiased', 'histogram_counts', ...
              'histogram_density', 'histogram_equal_counts', 'histogram_equal_density', ...
              'histogram_weighted', 'histogram_weighted_density', 'poly_fit', 'multi_fit', ...
              'theil_sen', 't_test_one_sample', 't_test_two_sample', 't_test_paired', ...
              't_test_one_sample_from_summary', 't_test_two_sample_from_summary', 'cohen_d', ...
              'hedges_g', 'f_test_variances', 'kolmogorov_sf', 'kuiper_sf', ...
              'kolmogorov_exact_sf', 'anderson_darling_sf', 'anderson_darling_sf_at', ...
              'ks_one_sample', 'kuiper_one_sample', 'anderson_darling_one_sample', ...
              'ks_two_sample', 'kuiper_two_sample', 'anderson_darling_k_sample', 'kaplan_meier', ...
              'kaplan_meier_at', 'kaplan_meier_quantile', 'kaplan_meier_mean', ...
              'kaplan_meier_interval', 'logrank_test', 'generalized_kendall', ...
              'ratio_of_means', 'ratio_of_means_from_summary', 'ratio_of_means_paired', ...
              'compare_two_groups', 'compare_paired', ...
              'anova_one_way', 'anova_one_way_from_summary', 'kruskal_wallis', ...
              'bartlett', 'bartlett_from_summary', 'levene', 'brown_forsythe', ...
              'chi_square_gof', 'chi_square_gof_uniform', 'chi_square_independence', ...
              'g_test_gof', 'g_test_independence', 'expected_counts', 'cramers_v', ...
              'phi_coefficient', 'mcnemar', 'p_adjust', 'reject', 'describe_sample'};
    % The comparison records and new batch statistics have dedicated replay tests.
    assert(isequal(sort(bound), sort([names listed])), 'bound function catalog differs');
end

function values = unpack(text)
    values = [];
    if ~strcmp(text, '-')
        values = hex2num(char(strsplit(text, ','))).';
    end
end

function inputs = arguments_for(row, count, n)
    args = unpack(row{5});
    opts = num2cell(args(end - count + 1:end));
    args = args(1:end - count);
    if ismember(n, 7:9)
        inputs = {reshape(typecast(args, 'uint64'), 2, 2).'};
    elseif ismember(n, [1:6 10 15:18 25 29:31])
        len = args(1);
        inputs = {args(2:len + 1), args(len + 2:end)};
    else
        inputs = {args};
    end
    if strcmp(row{2}, 'f32')
        inputs = cellfun(@single, inputs, 'UniformOutput', false);
        opts = cellfun(@single, opts, 'UniformOutput', false);
    end
    inputs = [inputs opts];
end

function matches = same_result(result, err, row)
    if isempty(err)
        status = 0;
        field = '-';
    else
        status = err.status;
        field = err.field;
        if isempty(field)
            field = '-';
        end
        assert(err.code == status && err.set == 0);
        numeric = {'expected', 'found', 'index', 'expected_value', 'found_value'};
        assert(~any(isfield(err, numeric)), 'unset detail fields must be absent');
    end
    if isstruct(result)
        result = cell2mat(struct2cell(result));
    end
    want = unpack(row{6});
    matches = status == str2double(row{7}) && strcmp(field, row{8}) && ...
              isequal(typecast(double(result(:)), 'uint64')(:), ...
                      typecast(want(:), 'uint64')(:));
end

%!test
%! % Given native fixture results, when replay runs, then every row agrees including NaN bits.
%! test_replay();

%!test
%! % Given an unset results variable, when replay runs, then its failure names the variable.
%! saved = getenv('RICEMATH_STATS_RESULTS');
%! unwind_protect
%!     unsetenv('RICEMATH_STATS_RESULTS');
%!     caught = false;
%!     try
%!         test_replay();
%!     catch err
%!         caught = true;
%!         assert(~isempty(strfind(err.message, 'RICEMATH_STATS_RESULTS')));
%!     end
%!     assert(caught);
%! unwind_protect_cleanup
%!     setenv('RICEMATH_STATS_RESULTS', saved);
%! end_unwind_protect
