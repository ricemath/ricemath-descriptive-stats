function test_page_examples()
    % TEST_PAGE_EXAMPLES Replay each marked example in the user guide.
    % Copyright (c) 2026 Kevin J. Rice
    document = fileread('docs/matlab.md');
    pattern = '<!-- checked-example -->\s*```matlab\n(.*?)```\s*```text\n(.*?)```';
    blocks = regexp(document, pattern, 'tokens');
    assert(numel(blocks) >= 38, 'missing function or error examples');
    for k = 1:numel(blocks)
        actual = evalc(blocks{k}{1});
        assert(strcmp(actual, blocks{k}{2}), ...
               'test_page_examples:output', 'example %d differs', k);
    end
end

%!test
%! test_page_examples();
