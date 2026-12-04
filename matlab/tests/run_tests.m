function failures = run_tests()
    % RUN_TESTS Run test() on every test_*.m file beside this file; return the failure count.
    %
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(files(k).name(1:end - 2), 'verbose');
        failures = failures + (total - passed);
    end
    printf('run_tests: %d failure(s)\n', failures);
end
