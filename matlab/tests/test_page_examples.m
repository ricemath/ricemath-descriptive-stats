function test_page_examples(document)
    % TEST_PAGE_EXAMPLES Replay each marked example in the user guide.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        document = fileread('docs/matlab.md');
    end
    pattern = '<!-- checked-example -->\s*```matlab\n(.*?)```\s*```text\n(.*?)```';
    blocks = regexp(document, pattern, 'tokens');
    assert(numel(blocks) >= 38, 'missing function or error examples');
    for k = 1:numel(blocks)
        actual = evalc(blocks{k}{1});
        assert(strcmp(actual, blocks{k}{2}), ...
               'test_page_examples:output', 'example %d differs', k);
    end
    command = ['RICEMATH_STATS_WASM="', pwd, ...
               '/target/wasm32-unknown-unknown/release/ricemath_descriptive_stats_wasm.wasm" ', ...
               'node --experimental-strip-types --test excel/tests/docs.test.ts ', ...
               'excel/tests/page-examples.test.ts'];
    [status, output] = system(command);
    assert(status == 0, output);
end

%!test
%! test_page_examples();

%!test
%! document = fileread('docs/matlab.md');
%! altered = regexprep(document, ...
%!                    '(<!-- checked-example -->[\s\S]*?```text\n)[^\n]+', ...
%!                    '$1changed output', 'once');
%! try
%!   test_page_examples(altered);
%!   error('test:missing', 'changed output was accepted');
%! catch err
%!   assert(err.identifier, 'test_page_examples:output');
%! end
