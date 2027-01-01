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
%!     m2 = str2double(row{6});
%!     if n > 1
%!       variance = m2 / (n - 1);
%!       assert(m{1}.variance(), variance, 1e-12 * max(abs(variance), 1e-300));
%!       assert(m{1}.standard_deviation(), sqrt(variance), ...
%!              1e-12 * max(sqrt(variance), 1e-300));
%!       assert(m{1}.standard_error(), sqrt(variance / n), ...
%!              1e-12 * max(sqrt(variance / n), 1e-300));
%!     end
%!     if n >= 4 && m2 > 0
%!       skew = sqrt(n) * str2double(row{7}) / m2^(3 / 2);
%!       kurt = n * str2double(row{8}) / m2^2 - 3;
%!       assert(m{1}.skewness(0), skew, 1e-10 * max(abs(skew), 1));
%!       assert(m{1}.skewness(1), sqrt(n * (n - 1)) / (n - 2) * skew, ...
%!              1e-10 * max(abs(skew), 1));
%!       assert(m{1}.kurtosis(0), kurt, 1e-10 * max(abs(kurt), 1));
%!       corrected = (n - 1) / ((n - 2) * (n - 3)) * ((n + 1) * kurt + 6);
%!       assert(m{1}.kurtosis(1), corrected, 1e-10 * max(abs(corrected), 1));
%!     end
%!   end
%! end

%!test
%! % Given the other rows, when pushed in arrays, then weighted, covariance and exponential agree.
%! rows = streaming_rows('weighted');
%! for k = 1:numel(rows)
%!   row = rows{k};
%!   w = ricemath.stats.running_weighted();
%!   w.push_array(streaming_list(row{3}), streaming_list(row{4}));
%!   xs = streaming_list(row{3});
%!   weights = streaming_list(row{4});
%!   one = ricemath.stats.running_weighted();
%!   for j = 1:numel(xs)
%!     one.push(xs(j), weights(j));
%!   end
%!   half = floor(numel(xs) / 2);
%!   left = ricemath.stats.running_weighted().push_array(xs(1:half), weights(1:half));
%!   right = ricemath.stats.running_weighted().push_array(xs(half + 1:end), weights(half + 1:end));
%!   left.merge(right);
%!   for state = {w, one, left}
%!     assert(state{1}.count(), numel(xs));
%!     want = str2double(row{7}) / str2double(row{5});
%!     assert(state{1}.variance(), want, 1e-12 * max(abs(want), 1e-300));
%!     assert(state{1}.mean(), str2double(row{6}), ...
%!            1e-12 * max(abs(str2double(row{6})), 1));
%!     assert(state{1}.sum_of_weights(), str2double(row{5}), ...
%!            1e-12 * abs(str2double(row{5})));
%!   end
%!   assert(w.sum_of_weights(), str2double(row{5}), 1e-13 * abs(str2double(row{5})));
%!   assert(w.mean(), str2double(row{6}), 1e-13 * max(abs(str2double(row{6})), 1e-300));
%! end
%! rows = streaming_rows('cov');
%! for k = 1:numel(rows)
%!   row = rows{k};
%!   c = ricemath.stats.running_covariance();
%!   c.push_array(streaming_list(row{3}), streaming_list(row{4}));
%!   xs = streaming_list(row{3});
%!   ys = streaming_list(row{4});
%!   one = ricemath.stats.running_covariance();
%!   for j = 1:numel(xs)
%!     one.push(xs(j), ys(j));
%!   end
%!   half = floor(numel(xs) / 2);
%!   left = ricemath.stats.running_covariance().push_array(xs(1:half), ys(1:half));
%!   right = ricemath.stats.running_covariance().push_array(xs(half + 1:end), ys(half + 1:end));
%!   left.merge(right);
%!   slope = str2double(row{9}) / str2double(row{7});
%!   intercept = str2double(row{6}) - slope * str2double(row{5});
%!   want_covariance = str2double(row{9}) / (numel(xs) - 1);
%!   for state = {c, one, left}
%!     assert(state{1}.count(), numel(xs));
%!     assert(state{1}.covariance(), want_covariance, ...
%!            1e-12 * max(abs(want_covariance), 1));
%!     assert(state{1}.slope(), slope, 1e-12 * max(abs(slope), 1));
%!     assert(state{1}.intercept(), intercept, 1e-12 * max(abs(intercept), 1));
%!   end
%!   assert(c.count(), numel(streaming_list(row{3})));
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
%!     assert(state{1}.count(), numel(xs));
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

%!test
%! % Given empty states, when initialized or merged, then counts stay zero.
%! for name = {'running_moments', 'running_weighted', 'running_covariance'}
%!   make = str2func(['ricemath.stats.' name{1}]);
%!   empty = make();
%!   other = make();
%!   assert(empty.count(), 0);
%!   empty.merge(other);
%!   assert(empty.count(), 0);
%! end

%!error <has too few values> ricemath.stats.running_weighted().mean();
%!error <has too few values> ricemath.stats.running_covariance().covariance();
%!error <vary|variance> ricemath.stats.running_moments().push_array([1 1 1 1]).skewness(0);
%!error <length> ricemath.stats.running_weighted().push_array([1 2], [1]);
%!error <length> ricemath.stats.running_covariance().push_array([1 2], [1]);
%!error <w: must be finite and above 0> ricemath.stats.running_weighted().push(1, -1);
