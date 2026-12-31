function test_errors()
    % TEST_ERRORS Octave tests of the two output error forms.
    %   Run by run_tests.m. The fixtures hold one error kind: invalid_input.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! id = '';
%! msg = '';
%! try
%!   ricemath.platesshells.sphere_pressure(1, -1);
%! catch caught
%!   id = caught.identifier;
%!   msg = caught.message;
%! end
%! assert(id, 'ricemath:platesshells:invalid_input');
%! assert(strncmp(msg, 'invalid input radius: ', 22));

%!test
%! [r, err] = ricemath_platesshells_call('sphere_pressure', 1, -1);
%! assert(isempty(r) && isnumeric(r));
%! assert(err.status, 1 + 2 * 256);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'radius');
%! assert(err.argument_index, 1);
%! assert(! isempty(err.reason));
%! assert(err.message, ['invalid input radius: ' err.reason]);

%!test
%! [r, err] = ricemath_platesshells_call('sphere_pressure', 2, 3);
%! assert(isempty(err) && isnumeric(err));
%! assert(r.n_meridian, 3);

%!test
%! plate = [2e11 -0.01 0.3];
%! [r, err] = ricemath_platesshells_call('circular_uniform', plate, 1, 0.5, 1000, 0.25);
%! assert(isempty(r));
%! assert(err.status, 1 + 1 * 256);
%! assert(err.field, 'h');
%! assert(err.argument_index, 0);

%!test
%! [r, err] = ricemath_platesshells_call('sphere_pressure', 1, -1);
%! single_err = ricemath_platesshells_call('sphere_pressure', single(1), single(3));
%! assert(class(single_err.n_hoop), 'single');
%! [r2, err2] = ricemath_platesshells_call('sphere_pressure', single(1), single(-1));
%! assert(err2.status, err.status);
%! assert(err2.field, err.field);

%!test
%! [r, err] = ricemath_platesshells_call('sphere_pressure', 1);
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.status, 1);
