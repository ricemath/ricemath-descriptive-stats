function test_shapes()
    % TEST_SHAPES Slice and buffer results match bits from one Rust run.
    % Expected bits: RICEMATH_STATS_RESULTS, the Rust fixture_results example.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function v = unpack(text)
%!  parts = strsplit(text, ',');
%!  v = zeros(1, numel(parts));
%!  for k = 1:numel(parts)
%!    v(k) = typecast(flipud(uint8(hex2dec(transpose(reshape(parts{k}, 2, []))))), 'double');
%!  end
%!endfunction
% Given Rust results, when each slice wrapper runs in both types, then its bits agree.
%!test
%! names = {'pearson_test', 'spearman_test', 'pearson', 'spearman', 'kendall_tau_b', ...
%!   'kendall_tau_b_merge', 'fisher_exact', 'fisher_conditional_odds_ratio', ...
%!   'fisher_odds_ratio_interval', 'mann_whitney', 'mean', 'variance', 'skewness', ...
%!   'kurtosis', 'weighted_mean', 'weighted_variance', 'weighted_variance_frequency', ...
%!   'weighted_variance_reliability', 'sort_values', 'median', 'rank', 'trimmed_mean', ...
%!   'winsorized_mean', 'hodges_lehmann', 'hodges_lehmann_shift', 'quantile', ...
%!   'quantile_sorted', 'iqr', 'weighted_quantile', 'weighted_quantile_sorted', ...
%!   'weighted_median', 'mad', 'mad_normal', 'sn', 'qn', 'wilcoxon'};
%! counts = [1 1 0 0 0 0 1 0 2 3 0 1 1 1 0 0 0 0 0 0 1 1 1 0 0 2 2 1 1 1 0 0 0 0 0 4];
%! seen = false(2, 36);
%! lines = strsplit(fileread(getenv('RICEMATH_STATS_RESULTS')), "\n");
%! for line = lines
%!   row = strsplit(line{1}, "\t");
%!   if numel(row) < 8 || ~strcmp(row{1}, 'R') || str2double(row{7}) ~= 0
%!     continue
%!   end
%!   n = str2double(row{3}) + 1;
%!   ty = 1 + strcmp(row{2}, 'f32');
%!   if n > 36 || ismember(n, 7:9) || seen(ty, n)
%!     continue
%!   end
%!   args = unpack(row{5});
%!   opts = num2cell(args(end - counts(n) + 1:end));
%!   args = args(1:end - counts(n));
%!   if ismember(n, [1:6 10 15:18 25 29:31])
%!     len = args(1);
%!     inputs = {args(2:len + 1), args(len + 2:end)};
%!   else
%!     inputs = {args};
%!   end
%!   if ty == 2
%!     inputs = cellfun(@single, inputs, 'UniformOutput', false);
%!   end
%!   got = feval(['ricemath.stats.' names{n}], inputs{:}, opts{:});
%!   if isstruct(got)
%!     got = transpose(cell2mat(struct2cell(got)));
%!   end
%!   want = unpack(row{6});
%!   assert(typecast(double(got(:)), 'uint64')(:), typecast(want(:), 'uint64')(:));
%!   assert(isa(got, 'single'), ty == 2);
%!   if ismember(n, [19 21])
%!     assert(size(got), [numel(want) 1]);
%!   end
%!   seen(ty, n) = true;
%! end
%! assert(all(all(seen(:, [1:6 10:36]))));
% Given incompatible lengths, when a paired wrapper runs, then it throws its identifier.
%!test
%! try
%!   ricemath.stats.pearson([1 2 3], [1 2]);
%!   assert(false, 'no error');
%! catch err
%!   assert(err.identifier, 'ricemath:stats:invalid_input');
%! end
% Given empty vectors, when sorting runs, then it returns an empty column.
%!test
%! assert(size(ricemath.stats.sort_values([])), [0 1]);
% Given row or column inputs and array options, when called, then shape and inputs persist.
%!test
%! x = [4 1 3 2];
%! assert(ricemath.stats.sort_values(x), [1; 2; 3; 4]);
%! assert(x, [4 1 3 2]);
%! assert(ricemath.stats.mean(x.'), ricemath.stats.mean(x));
%! r = ricemath.stats.quantile(single(x), [0 0.5 1], 6);
%! assert(isa(r, 'single'));
%! assert(size(r), [1 3]);
%! assert(r, single([1 2.5 4]));
%! r = ricemath.stats.rank(x, [0 4]);
%! assert(size(r), [4 2]);
%! assert(r, [4 4; 1 1; 3 3; 2 2]);
% Given malformed slice inputs, when called, then validation throws the stable identifier.
%!test
%! calls = {@() ricemath.stats.mean(ones(2)), @() ricemath.stats.mean([1 2i]), ...
%!   @() ricemath.stats.weighted_mean([1 2], 1), @() ricemath.stats.mean([]), ...
%!   @() ricemath.stats.variance([1 2], 0.5)};
%! for call = calls
%!   try
%!     call{1}();
%!     assert(false, 'no error');
%!   catch err
%!     assert(err.identifier, 'ricemath:stats:invalid_input');
%!   end
%! end
