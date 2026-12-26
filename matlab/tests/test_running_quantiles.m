function test_running_quantiles()
    % TEST_RUNNING_QUANTILES Running histogram and quantile sketch: oracle rows, merge, skip
    % forms, errors.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function assert_error(f)
%!  failed = false;
%!  try
%!    f();
%!  catch err
%!    failed = strncmp(err.identifier, 'ricemath:stats:', 15);
%!  end
%!  assert(failed);
%!endfunction

%!function x = quantile_data(n)
%!  k = (1:n)';
%!  x = mod(k * 7919 + 13, 10007) / 10007 * 999 - 400;
%!endfunction

%!function v = exact_quantile(x, q)
%!  s = sort(x);
%!  v = s(max(ceil(q * numel(x)), 1));
%!endfunction

%!test
%! % Given the oracle data, when one call takes the whole array, then counts and quantiles agree.
%! x = quantile_data(3000);
%! edges = -400:10:600;
%! h = ricemath.stats.running_histogram(edges);
%! h.push_array(x);
%! want = zeros(1, 100);
%! for k = 1:100
%!   want(k) = sum(x >= edges(k) & x < edges(k + 1));
%! end
%! assert(h.counts(), want);
%! s = ricemath.stats.quantile_sketch(0.01, 1e-3, 2048);
%! s.push_array(x);
%! for q = [0.01 0.5 0.95 0.99]
%!   [v, holds] = s.quantile(q);
%!   e = exact_quantile(x, q);
%!   assert(holds);
%!   assert(abs(v - e) <= 0.01 * abs(e));
%!   b = h.quantile_bins(q);
%!   assert(b(1) <= e && e <= b(2));
%! end

%!test
%! % Given an array in two parts, when the states are merged, then the result equals one pass.
%! x = quantile_data(3000);
%! edges = -400:10:600;
%! whole = ricemath.stats.running_histogram(edges).push_array(x);
%! left = ricemath.stats.running_histogram(edges).push_array(x(1:1000));
%! right = ricemath.stats.running_histogram(edges).push_array(x(1001:end));
%! left.merge(right);
%! assert(left.counts(), whole.counts());
%! sw = ricemath.stats.quantile_sketch(0.01, 1e-3, 512).push_array(x);
%! sl = ricemath.stats.quantile_sketch(0.01, 1e-3, 512).push_array(x(1:1000));
%! sr = ricemath.stats.quantile_sketch(0.01, 1e-3, 512).push_array(x(1001:end));
%! sl.merge(sr);
%! assert(sl.quantile(0.5), sw.quantile(0.5));

%!test
%! % Given an array with missing values, when the skip forms run, then the result equals the
%! % clean array.
%! x = quantile_data(500);
%! dirty = [x; NaN; Inf; NaN];
%! edges = -400:10:600;
%! a = ricemath.stats.running_histogram(edges);
%! assert(a.push_array_skipping(dirty), 3);
%! b = ricemath.stats.running_histogram(edges).push_array(x);
%! assert(a.counts(), b.counts());
%! s = ricemath.stats.quantile_sketch(0.01, 1e-3, 512);
%! assert(s.push_array_skipping(dirty), 3);
%! t = ricemath.stats.quantile_sketch(0.01, 1e-3, 512).push_array(x);
%! assert(s.quantile(0.9), t.quantile(0.9));

%!test
%! % Given an empty array and invalid arguments, when they are passed, then the result agrees
%! % with the C interface.
%! h = ricemath.stats.running_histogram(0:1:3);
%! h.push_array([]);
%! assert(h.counts(), [0 0 0]);
%! assert(h.push_array_skipping([]), 0);
%! assert_error(@() h.quantile_bins(0.5));
%! assert_error(@() h.push_array([1; NaN]));
%! assert(h.counts(), [0 0 0]);
%! assert_error(@() ricemath.stats.running_histogram([2 1]));
%! assert_error(@() ricemath.stats.quantile_sketch(2, 1e-3, 8));
%! s = ricemath.stats.quantile_sketch(0.01, 1e-3, 8);
%! assert_error(@() s.quantile(0.5));
