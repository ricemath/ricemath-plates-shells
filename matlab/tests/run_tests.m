function failures = run_tests()
    % RUN_TESTS Run test() on every test_*.m file next to this file.
    %   failures = run_tests()
    %
    % Inputs: none.
    %
    % Outputs:
    %   failures: number of failed tests; a test file with no test counts as one failure.
    %
    % Errors: none.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        name = files(k).name(1:end - 2);
        [passed, total] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, passed, total);
        failures = failures + max(total - passed, total == 0);
    end
    printf('failures: %d\n', failures);
end
