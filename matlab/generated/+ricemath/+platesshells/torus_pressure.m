function result = torus_pressure(p, a, r0, phi)
%TORUS_PRESSURE Membrane forces of a torus under pressure.
%   result = ricemath.platesshells.torus_pressure(p, a, r0, phi)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   p: pressure or force (consistent units)
%   a: length (consistent units)
%   r0: length (consistent units)
%   phi: angle in radian
%
% Outputs:
%   result: struct with the fields n_meridian, n_hoop (the C field names).
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('torus_pressure', p, a, r0, phi);
end
