function failures = run_tests()
    % RUN_TESTS Run test() on every test_*.m file beside this file.
    %
    %   failures = run_tests()
    %
    % Outputs:
    %   failures: number of failed %!test blocks, 0 when all pass.
    %
    % Errors:
    %   none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [passed, total] = test(name, 'normal');
        failures = failures + (total - passed);
    end
    printf('run_tests: %d failure(s)\n', failures);
end
