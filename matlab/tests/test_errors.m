function test_errors()
    % TEST_ERRORS Check both public output forms for the error kinds in the fixtures.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given empty data, when two outputs are requested, then detail is returned without a throw.
%! [result, err] = ricemath.stats.mean([]);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'data');
%! assert(err.reason, 'has too few values');
%! assert(err.message, 'invalid input data: has too few values');
%! assert(~isfield(err, 'expected'));
%! assert(~isfield(err, 'found'));
%! assert(~isfield(err, 'index'));
%! assert(~isfield(err, 'expected_value'));
%! assert(~isfield(err, 'found_value'));

%!test
%! % Given constant data, when two outputs are requested, then no-value detail is returned.
%! [result, err] = ricemath.stats.skewness([1 1 1], 0);
%! assert(isempty(result));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(err.message, ['no value: ' err.reason]);

%!test
%! % Given invalid data, when one output is requested, then the Rust Display text is thrown.
%! caught = false;
%! try
%!     result = ricemath.stats.mean([]);
%! catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:stats:invalid_input');
%!     assert(err.message, 'invalid input data: has too few values');
%! end
%! assert(caught);

%!test
%! % Given constant data, when one output is requested, then a no-value error is thrown.
%! caught = false;
%! try
%!     result = ricemath.stats.skewness([1 1 1], 0);
%! catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:stats:no_value');
%!     assert(strncmp(err.message, 'no value: ', 10));
%! end
%! assert(caught);

%!test
%! % Given valid data, when two outputs are requested, then the error output is empty.
%! [result, err] = ricemath.stats.mean([1 2 3]);
%! assert(result, 2);
%! assert(isempty(err));

%!test
%! % Given a broadcast error after a success, when two outputs run, then no partial result escapes.
%! [result, err] = ricemath.stats.variance([1 2 3], [0 99]);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'bias');
%! assert(err.message, ['invalid input bias: ' err.reason]);
