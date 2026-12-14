function test_pkg()
%TEST_PKG Octave test: build the package, install it under a temporary prefix, load it, call it.
%   Run by run_tests.m. Nothing is written into the source tree.
%
% Copyright (c) 2026 Kevin J. Rice
end

%!function restore(work, prefix, list, old_path)
%!  path(old_path);
%!  pkg('prefix', prefix);
%!  pkg('local_list', list);
%!  confirm_recursive_rmdir(false, 'local');
%!  rmdir(work, 's');
%!endfunction

%!test
%! here = fileparts(which('test_pkg'));
%! root = fileparts(fileparts(here));
%! mex_file = which('ricemath_platesshells_mex');
%! assert(! isempty(mex_file));
%! work = tempname();
%! mkdir(work);
%! old_prefix = pkg('prefix');
%! old_list = pkg('local_list');
%! old_path = path();
%! cleanup = onCleanup(@() restore(work, old_prefix, old_list, old_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! tarball = build_pkg(fullfile(work, 'out'), mex_file);
%! assert(exist(tarball, 'file'), 2);
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! mkdir(fullfile(work, 'prefix'));
%! mkdir(fullfile(work, 'arch'));
%! pkg('install', '-local', tarball);
%! pkg('load', 'ricemath-platesshells');
%! r = ricemath.platesshells.sphere_pressure(2, 3);
%! assert(r.n_hoop, 3);
%! info = pkg('list');
%! assert(any(strcmp(cellfun(@(p) p.name, info, 'UniformOutput', false), 'ricemath-platesshells')));
%! pkg('unload', 'ricemath-platesshells');
%! pkg('uninstall', 'ricemath-platesshells');

%!test
%! here = fileparts(which('test_pkg'));
%! root = fileparts(fileparts(here));
%! desc = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
%! cargo = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(cargo, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(regexp(desc, ['Version: ' regexptranslate('escape', tok{1}) '\n'], 'once') > 0);
%! assert(! isempty(strfind(desc, 'License: MIT OR Apache-2.0')));
%! assert(! isempty(strfind(desc, 'Depends: octave (>= 8.0.0)')));
