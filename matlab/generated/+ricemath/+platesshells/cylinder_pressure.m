function result = cylinder_pressure(p, radius)
%CYLINDER_PRESSURE Membrane forces of a cylinder under pressure.
%   result = ricemath.platesshells.cylinder_pressure(p, radius)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   p: pressure or force (consistent units)
%   radius: length (consistent units)
%
% Outputs:
%   result: struct with the fields n_meridian, n_hoop (the C field names).
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('cylinder_pressure', p, radius);
end
