function test_docs()
%TEST_DOCS Octave tests: the document docs/matlab.md matches the example and the function list.
%   Run by run_tests.m.
%
% Copyright (c) 2026 Kevin J. Rice
end

%!function text = block_after(doc, marker, lang)
%!  % Text of the first fenced block of language lang at or after marker ('' = from the start).
%!  start = 1;
%!  if ! isempty(marker)
%!    start = strfind(doc, marker)(1);
%!  end
%!  open = strfind(doc(start:end), ["```" lang "\n"])(1) + start - 1;
%!  from = open + numel(lang) + 4;
%!  close = strfind(doc(from:end), "```\n")(1) + from - 1;
%!  text = doc(from:close - 1);
%!endfunction

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_docs'))));
%!endfunction

%!test
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! assert(block_after(doc, 'Example', 'matlab')(end - numel(script) + 1:end), script);
%! expected = strsplit(block_after(doc, marker, 'text'), "\n");
%! actual = strsplit(evalc('run(fullfile(root, ''matlab'', ''examples'', ''example.m''))'), "\n");
%! assert(numel(actual), numel(expected));
%! for k = 1:numel(expected)
%!   assert(actual{k}, expected{k}, sprintf('docs/matlab.md output line %d differs', k));
%! end

%!test
%! root = repo_root();
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! [status, out] = system(['python3 -I "' root '/tools/matlab/gen_mex.py" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! for k = 1:numel(names)
%!   assert(! isempty(strfind(doc, ['`' names{k} '`'])), ['not in docs/matlab.md: ' names{k}]);
%! end
