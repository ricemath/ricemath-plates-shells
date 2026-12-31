function test_docs()
    % TEST_DOCS Check the MATLAB and Octave user page and execute its examples.
    %   Run by run_tests.m.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_docs'))));
%!endfunction

%!function [doc, names] = page_inputs()
%!  root = repo_root();
%!  doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%!  files = dir(fullfile(root, 'matlab', 'generated', '+ricemath', '+platesshells', '*.m'));
%!  names = cellfun(@(s) s(1:end - 2), {files.name}, 'UniformOutput', false);
%!  names{end + 1} = 'ricemath_platesshells_call';
%!endfunction

%!function body = function_body(doc, name)
%!  pattern = ['(?m)^### `' name '`\n(.*?)(?=^#{1,3} |\z)'];
%!  found = regexp(doc, pattern, 'tokens', 'once');
%!  assert(! isempty(found), ['missing function section: ' name]);
%!  body = found{1};
%!endfunction

%!test
%! % Given the page, when checked, then its sections and footer follow the user format.
%! [doc, names] = page_inputs();
%! assert(strncmp(doc, '# MATLAB and Octave', 19));
%! headers = {'**Languages:**', '## Install', '## Quick start', '## Functions', ...
%!            '## Errors', '## Number types', '## Accuracy', '## Release notes', ...
%!            '## Help', '## Technical notes'};
%! previous = 0;
%! for k = 1:numel(headers)
%!   found = strfind(doc, headers{k});
%!   assert(! isempty(found) && found(1) > previous, ['missing or misplaced: ' headers{k}]);
%!   previous = found(1);
%! end
%! assert(! isempty(strfind(doc, ['[MATLAB and Octave](https://github.com/ricemath/', ...
%!   'ricemath-plates-shells/blob/main/docs/matlab.md)'])));
%! assert(! isempty(strfind(doc, '**[justanyone.com](https://justanyone.com)**')));
%! assert(! isempty(strfind(doc, 'Copyright (c) 2026 Kevin J. Rice. Licensed under the')));
%! assert(! isempty(regexp(doc, '<!-- user-page -->\s*$', 'once')));
%! banned = {'## Status', '## Why this route', '## Lint and tests', 'PLAN.md', ...
%!           'dev-0', 'mutants', 'fixture', 'route O', 'route X', 'O/X', 'names no overlap'};
%! for k = 1:numel(banned)
%!   assert(isempty(strfind(lower(doc), lower(banned{k}))), ['internal text: ' banned{k}]);
%! end

%!test
%! % Given each public wrapper, when checked, then it has seven fields and a linked section.
%! [doc, names] = page_inputs();
%! reference = fileread(fullfile(repo_root(), 'docs', 'pages', 'functions.md'));
%! parts = {'In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'};
%! for k = 1:numel(names)
%!   name = names{k};
%!   body = function_body(doc, name);
%!   assert(! isempty(strfind(doc, ['[`' name '`](#' name ')'])));
%!   for j = 1:numel(parts)
%!     assert(! isempty(strfind(body, ['**' parts{j} ':**'])), [name ': missing ' parts{j}]);
%!   end
%!   assert(! isempty(strfind(body, '| Name | Type | Unit | Meaning | Limits |')));
%!   assert(! isempty(strfind(body, '```matlab')) && ! isempty(strfind(body, '```text')));
%!   if ! any(strcmp(name, {'version', 'ricemath_platesshells_call'}))
%!     ref = function_body(reference, name);
%!     pattern = '\*\*In plain words:\*\* (.*?)\n\n';
%!     actual = regexp(body, pattern, 'tokens', 'once');
%!     expected = regexp(ref, pattern, 'tokens', 'once');
%!     assert(actual{1}, expected{1});
%!   end
%! end

%!test
%! % Given runnable page examples, when executed, then each prints the documented output.
%! [doc, names] = page_inputs();
%! start = strfind(doc, '## Quick start');
%! pairs = regexp(doc(start(1):end), '```matlab\n(.*?)```\s*```text\n(.*?)```', 'tokens');
%! assert(numel(pairs), numel(names) + 2);
%! for k = 1:numel(pairs)
%!   actual = evalc(pairs{k}{1});
%!   assert(actual, pairs{k}{2}, sprintf('example %d output differs', k));
%! end
