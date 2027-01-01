function test_streaming()
    % TEST_STREAMING Replay tests/data/streaming.tsv through the running statistics classes.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = streaming_rows(kind)
%!  text = fileread(fullfile('tests', 'data', 'streaming.tsv'));
%!  lines = strsplit(strtrim(text), "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    if strncmp(lines{k}, [kind "\t"], numel(kind) + 1)
%!      rows{end + 1} = strsplit(lines{k}, "\t"); %#ok<AGROW>
%!    end
%!  end
%!endfunction

%!function v = streaming_list(text)
%!  v = str2double(strsplit(text, ','));
%!endfunction

%!test
%! % Given the moments rows, when pushed one by one and merged, then the results agree.
%! rows = streaming_rows('moments');
%! assert(numel(rows) > 0);
%! for k = 1:numel(rows)
%!   row = rows{k};
%!   xs = streaming_list(row{3});
%!   n = str2double(row{4});
%!   one = ricemath.stats.running_moments();
%!   for x = xs
%!     one.push(x);
%!   end
%!   half = floor(numel(xs) / 2);
%!   left = ricemath.stats.running_moments().push_array(xs(1:half));
%!   right = ricemath.stats.running_moments().push_array(xs(half + 1:end));
%!   left.merge(right);
%!   for m = {one, left}
%!     assert(m{1}.count(), n);
%!     assert(m{1}.mean(), str2double(row{5}), 1e-12 * max(abs(str2double(row{5})), 1e-300));
%!     assert(m{1}.variance_population(), str2double(row{6}) / n, ...
%!            1e-12 * max(abs(str2double(row{6}) / n), 1e-300));
%!     assert(m{1}.min(), str2double(row{9}));
%!     assert(m{1}.max(), str2double(row{10}));
%!   end
%! end

%!test
%! % Given the other rows, when pushed in arrays, then weighted, covariance and exponential agree.
%! rows = streaming_rows('weighted');
%! for k = 1:numel(rows)
%!   row = rows{k};
%!   w = ricemath.stats.running_weighted();
%!   w.push_array(streaming_list(row{3}), streaming_list(row{4}));
%!   assert(w.sum_of_weights(), str2double(row{5}), 1e-13 * abs(str2double(row{5})));
%!   assert(w.mean(), str2double(row{6}), 1e-13 * max(abs(str2double(row{6})), 1e-300));
%! end
%! rows = streaming_rows('cov');
%! for k = 1:numel(rows)
%!   row = rows{k};
%!   c = ricemath.stats.running_covariance();
%!   c.push_array(streaming_list(row{3}), streaming_list(row{4}));
%!   assert(c.count(), uint64(numel(streaming_list(row{3}))));
%!   want_correlation = str2double(row{9}) / sqrt(str2double(row{7}) * str2double(row{8}));
%!   assert(c.correlation(), want_correlation, 1e-12);
%!   want = str2double(row{9}) / str2double(row{7});
%!   assert(c.slope(), want, 1e-12 * max(abs(want), 1));
%! end
%! rows = streaming_rows('ewm');
%! for k = 1:numel(rows)
%!   row = rows{k};
%!   e = ricemath.stats.exponential_moments(str2double(row{3})).push_array(streaming_list(row{4}));
%!   xs = streaming_list(row{4});
%!   one = ricemath.stats.exponential_moments(str2double(row{3}));
%!   for x = xs
%!     one.push(x);
%!   end
%!   for state = {e, one}
%!     assert(state{1}.count(), uint64(numel(xs)));
%!     assert(state{1}.mean(), str2double(row{5}), ...
%!            1e-13 * max(abs(str2double(row{5})), 1));
%!     assert(state{1}.variance(), str2double(row{6}), ...
%!            1e-12 * max(abs(str2double(row{6})), 1));
%!     assert(state{1}.standard_deviation(), sqrt(str2double(row{6})), ...
%!            1e-12 * max(sqrt(str2double(row{6})), 1));
%!   end
%! end

%!test
%! % Given float precision, when four values are pushed, then the mean is 2.5.
%! m = ricemath.stats.running_moments('single').push_array([1 2 3 4]);
%! assert(m.mean(), 2.5, 1e-6);

%!error <ricemath:stats:invalid_input|has too few|finite|nan> ...
%! ricemath.stats.running_moments().push(NaN);

%!error <has too few values> ricemath.stats.running_moments().mean();

%!error <alpha> ricemath.stats.exponential_moments(0);
