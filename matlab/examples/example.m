% Example of ricemath.platesshells: five calls and one error in the two-output form.
%
% Copyright (c) 2026 Kevin J. Rice
plate = [2e11 0.01 0.3];
r = ricemath.platesshells.circular_uniform(plate, 1, 0.5, 1000, [0 0.25 0.5]);
fprintf('circular_uniform w = %.12g %.12g %.12g\n', r.w);
s = ricemath.platesshells.sphere_pressure(2, 3);
fprintf('sphere_pressure n_meridian = %.12g, n_hoop = %.12g\n', s.n_meridian, s.n_hoop);
c = ricemath.platesshells.cylinder_pressure(2, 3);
fprintf('cylinder_pressure fields: %s\n', strjoin(fieldnames(c)', ' '));
n = ricemath.platesshells.navier_uniform(plate, [1 1], 1000, [0.5 0.5], 10);
fprintf('navier_uniform mx = %.12g\n', n.mx);
fprintf('version = %s\n', ricemath.platesshells.version());
[~, err] = ricemath_platesshells_call('sphere_pressure', 1, -1);
fprintf('error: status %d, kind %s, field %s\n', err.status, err.kind_name, err.field);
