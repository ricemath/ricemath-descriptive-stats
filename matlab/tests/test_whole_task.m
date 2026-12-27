function test_whole_task()
    % TEST_WHOLE_TASK Check comparison record fields against their component calls.
    % Copyright (c) 2026 Kevin J. Rice
    for precision = {@double, @single}
        cast = precision{1};
        x = cast([10 12 14]);
        y = cast([11 13 15 17]);
        confidence = cast(9 / 10);
        r = ricemath.stats.compare_two_groups(x, y, confidence);
        t = ricemath.stats.t_test_two_sample(x, y, 1, confidence);
        assert(numel(fieldnames(r)), 14);
        assert(isa(r.difference, class(x)));
        assert(r.count_x, cast(numel(x)));
        assert(r.count_y, cast(numel(y)));
        assert(r.mean_x, ricemath.stats.mean(x));
        assert(r.mean_y, ricemath.stats.mean(y));
        assert(r.difference, t.estimate);
        assert(r.t, t.statistic);
        assert(r.df, t.df);
        assert(r.p_two_sided, t.p_two_sided);
        assert(r.difference_low, t.ci_low);
        assert(r.difference_high, t.ci_high);
        assert(r.cohen_d, ricemath.stats.cohen_d(x, y));
        assert(r.hedges_g, ricemath.stats.hedges_g(x, y));
        assert(r.g_low < r.hedges_g && r.hedges_g < r.g_high);

        before = cast([1 2 3 4]);
        after = cast([2 2 5 7]);
        r = ricemath.stats.compare_paired(before, after, confidence);
        t = ricemath.stats.t_test_paired(after, before, confidence);
        assert(numel(fieldnames(r)), 11);
        assert(isa(r.mean_difference, class(before)));
        assert(r.count, cast(numel(before)));
        assert(r.mean_difference, t.estimate);
        assert(r.sd_difference, sqrt(ricemath.stats.variance(after - before, 1)));
        assert(r.t, t.statistic);
        assert(r.df, t.df);
        assert(r.p_two_sided, t.p_two_sided);
        assert(r.difference_low, t.ci_low);
        assert(r.difference_high, t.ci_high);
        assert(r.effect_dz, r.mean_difference / r.sd_difference);
        assert(r.dz_low < r.effect_dz && r.effect_dz < r.dz_high);
    end
end

%!test
%! test_whole_task();

%!test
%! for fun = {@ricemath.stats.compare_two_groups, @ricemath.stats.compare_paired}
%!   for confidence = {0, 1, NaN, Inf}
%!     [r, err] = fun{1}([1 2 3], [2 4 5], confidence{1});
%!     assert(isempty(r));
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.field, 'confidence');
%!   end
%! end

%!test
%! [r, err] = ricemath.stats.compare_two_groups([1 NaN], [2 3], 9 / 10);
%! assert(isempty(r));
%! assert(err.field, 'x');
%! [r, err] = ricemath.stats.compare_paired([1 2 3], [2 3], 9 / 10);
%! assert(isempty(r));
%! assert(err.field, 'after');
%! [r, err] = ricemath.stats.compare_paired([1 2 3], [2 3 Inf], 9 / 10);
%! assert(isempty(r));
%! assert(err.field, 'after');
