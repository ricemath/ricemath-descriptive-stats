function test_streaming_coverage()
    % TEST_STREAMING_COVERAGE Check the documented names of the streaming C operations.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the C operations, when coverage is read, then each existing MATLAB method is named.
%! coverage = fileread('docs/language-coverage.md');
%! gaps = fileread('tools/language_gaps/matlab.txt');
%! groups = {
%!   'running_covariance', {'init', 'push', 'push_array', 'merge', ...
%!                          'covariance', 'slope', 'intercept'};
%!   'running_moments', {'init', 'push', 'push_array', 'merge', 'count', 'mean', ...
%!                      'variance', 'variance_population', 'standard_deviation', ...
%!                      'standard_error', 'min', 'max', 'skewness', 'kurtosis'};
%!   'running_weighted', {'init', 'push', 'push_array', 'merge', 'count', ...
%!                       'mean', 'variance', 'sum_of_weights'}
%! };
%! for k = 1:size(groups, 1)
%!   cls = ['ricemath.stats.' groups{k, 1}];
%!   available = methods(cls);
%!   for op = groups{k, 2}
%!     name = [groups{k, 1} '_' op{1}];
%!     alias = cls;
%!     if ~strcmp(op{1}, 'init')
%!       alias = [cls '.' op{1}];
%!       assert(any(strcmp(available, op{1})), alias);
%!     end
%!     row = ['| matlab | ' name ' | the name is ' alias ' |'];
%!     assert(~isempty(strfind(coverage, row)), ['coverage row: ' name]);
%!     assert(isempty(regexp(gaps, ['(?m)^' name '$'], 'once')), ['gap: ' name]);
%!   end
%! end
%! % Given the managed workspace, when coverage is read, then the helper is explained.
%! assert(~isempty(strfind(coverage, '| matlab | theil_sen_work_len |')));
%! assert(isempty(regexp(gaps, '(?m)^theil_sen_work_len$', 'once')));
