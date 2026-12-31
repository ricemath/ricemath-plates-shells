function test_uncertain()
    % TEST_UNCERTAIN Octave test: numbers with an uncertainty in every in-scope function.
    %   Run by run_tests.m. Replays tests/data/uncertain_reference.tsv and fails when a function
    %   that docs/uncertainty-scope.md marks as in scope has no uncertain form.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function root = repo_root()
%!  root = fileparts(fileparts(fileparts(which('test_uncertain'))));
%!endfunction

%!function names = scope_names()
%! % In-scope function names of docs/uncertainty-scope.md; plate::new is not a MATLAB function.
%!  text = fileread(fullfile(repo_root(), 'docs', 'uncertainty-scope.md'));
%!  tok = regexp(text, '\| `\w+::(\w+)` \| In scope', 'tokens');
%!  names = cellfun(@(t) t{1}, tok, 'UniformOutput', false);
%!  names = setdiff(names, {'new'});
%!endfunction

%!function rows = reference_rows()
%!  lines = strsplit(fileread(fullfile(repo_root(), 'tests', 'data', ...
%!                                     'uncertain_reference.tsv')), "\n");
%!  rows = {};
%!  for k = 1:numel(lines)
%!    if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
%!      continue;
%!    end
%!    rows{end + 1} = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
%!  end
%!endfunction

%!function v = nums(text)
%!  v = cellfun(@str2double, strsplit(text, ','));
%!endfunction

%!function varargout = measured_call(name, method, x, u)
%! % Build the uncertain call: one record per input, in the order of the plain function.
%!  has_plate = any(strcmp(name, {'circular_uniform', 'annular_uniform', 'annular_inner_load', ...
%!                                'circular_point', 'circular_patch'}));
%!  args = {};
%!  at = 1;
%!  if has_plate
%!    args{end + 1} = struct('value', x(1:3), 'std_dev', u(1:3));
%!    args{end + 1} = double(strcmp(method, 'clamped'));
%!    at = 4;
%!  end
%!  for k = at:numel(x)
%!    args{end + 1} = struct('value', x(k), 'std_dev', u(k));
%!  end
%!  [varargout{1:nargout}] = ricemath_platesshells_call(name, args{:});
%!endfunction

%!function plain = plain_call(name, method, x)
%!  has_plate = any(strcmp(name, {'circular_uniform', 'annular_uniform', 'annular_inner_load', ...
%!                                'circular_point', 'circular_patch'}));
%!  if has_plate
%!    plain = ricemath_platesshells_call(name, x(1:3), double(strcmp(method, 'clamped')), ...
%!                                       num2cell(x(4:end)){:});
%!  else
%!    plain = ricemath_platesshells_call(name, num2cell(x){:});
%!  end
%!endfunction

%!test
%! % Every in-scope function has an uncertain form and at least one reference row.
%! warning('off', 'ricemath:platesshells:near_limit');
%! rows = reference_rows();
%! seen = cellfun(@(r) r{1}, rows, 'UniformOutput', false);
%! names = scope_names();
%! assert(numel(names) >= 12);
%! for k = 1:numel(names)
%!   assert(any(strcmp(names{k}, seen)), ['no reference row for ' names{k}]);
%!   assert(any(strcmp(names{k}, ricemath_platesshells_call('functions'))), ...
%!          ['no MATLAB function ' names{k}]);
%! end

%!test
%! % Replay: value bits of the plain call, std_dev and gradient of the reference.
%! warning('off', 'ricemath:platesshells:near_limit');
%! rows = reference_rows();
%! for k = 1:numel(rows)
%!   r = rows{k};
%!   if strcmp(r{1}, 'plate')
%!     continue;
%!   end
%!   x = nums(r{3});
%!   u = nums(r{4});
%!   index = str2double(r{5});
%!   res = measured_call(r{1}, r{2}, x, u);
%!   fields = fieldnames(plain_call(r{1}, r{2}, x));
%!   plain = plain_call(r{1}, r{2}, x);
%!   out = res.(fields{index + 1});
%!   assert(num2hex(out.value), num2hex(plain.(fields{index + 1})), ['value bits: ' r{1}]);
%!   want = nums(r{8});
%!   assert(out.std_dev, want, 1e-9 * abs(want) + 1e-300);
%!   g = nums(r{7});
%!   assert(res.gradient(index + 1, :), g, 1e-9 * max(abs(g)) + 1e-300);
%! end

%!test
%! % The plain call is unchanged: numeric fields, no gradient.
%! res = ricemath_platesshells_call('sphere_pressure', 2.0, 3.0);
%! assert(isnumeric(res.n_meridian));
%! assert(! isfield(res, 'gradient'));

%!test
%! % A std_dev that is negative or NaN gives an error that names std_dev.
%! for bad = [-1, NaN, Inf]
%!   try
%!     ricemath_platesshells_call('sphere_pressure', struct('value', 2.0, 'std_dev', bad), 3.0);
%!     error('no error');
%!   catch err
%!     assert(! isempty(strfind(err.message, 'std_dev')), err.message);
%!   end
%! end

%!test
%! % An array of structs is not in scope and gives an error.
%! s = repmat(struct('value', 2.0, 'std_dev', 0.1), 1, 2);
%! try
%!   ricemath_platesshells_call('sphere_pressure', s, 3.0);
%!   error('no error');
%! catch err
%!   assert(strcmp(err.identifier, 'ricemath:platesshells:invalid_input'));
%! end

%!test
%! % All inputs exact gives std_dev 0.
%! res = ricemath_platesshells_call('sphere_pressure', struct('value', 2.0, 'std_dev', 0), 3.0);
%! assert(res.n_meridian.std_dev, 0);
