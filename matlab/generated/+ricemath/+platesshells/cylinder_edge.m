function result = cylinder_edge(plate, radius, loads, x)
%CYLINDER_EDGE Cylinder edge bending; loads points to [m0, q0].
%   result = ricemath.platesshells.cylinder_edge(plate, radius, loads, x)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   plate: [E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)
%   radius: length (consistent units)
%   loads: [m0, q0]: edge moment and shear (1x2 real)
%   x: length (consistent units)
%
% Outputs:
%   result: struct with the fields w, slope, mx, qx (the C field names).
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('cylinder_edge', plate, radius, loads, x);
end
