function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the generated wrappers.
    %   Run by run_tests.m. The expected bit patterns come from one run of the C library
    %   (the Rust code) for the stated inputs; they are checked with typecast.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! plate = [2e11 0.01 0.3];
%! r = ricemath.platesshells.circular_uniform(plate, 1, 0.5, 1000, [0 0.25 0.5]);
%! assert(dec2hex(typecast(r.w(2), 'uint64')), '3EFF7318FC504816');

%!test
%! r = ricemath.platesshells.sphere_pressure(2, 3);
%! assert(dec2hex(typecast(r.n_meridian, 'uint64')), '4008000000000000');
%! assert(dec2hex(typecast(r.n_hoop, 'uint64')), '4008000000000000');

%!test
%! plate = [2e11 0.01 0.3];
%! r = ricemath.platesshells.navier_uniform(plate, [1 1], 1000, [0.5 0.5], 10);
%! assert(dec2hex(typecast(r.mx, 'uint64')), '4047FBC6831AD36B');

%!test
%! plate = [2e11 0.01 0.3];
%! r = ricemath.platesshells.circular_uniform(plate, 1, 0.5, 1000, ones(2, 3) * 0.25);
%! assert(size(r.w), [2 3]);
%! assert(size(r.shear), [2 3]);
%! assert(isequal(fieldnames(r)', {'w', 'slope', 'mr', 'mt', 'shear'}));
%! s = ricemath.platesshells.sphere_pressure(single([2 4]), single(3));
%! assert(class(s.n_hoop), 'single');
%! assert(size(s.n_hoop), [1 2]);

%!test
%! id = '';
%! try
%!   ricemath.platesshells.sphere_pressure(1, -1);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:platesshells:invalid_input');

%!test
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.platesshells.version(), tok{1});

%!test
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! [status, out] = system(['python3 -I "' root '/tools/matlab/gen_mex.py" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! assert(numel(names) > 19);
%! pkg = fullfile(root, 'matlab', 'generated', '+ricemath', '+platesshells');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(pkg, [names{k} '.m']), 'file'), 2);
%! end
%! bound = ricemath_platesshells_call('functions');
%! assert(sort(bound), sort(names(~strcmp(names, 'version'))));
