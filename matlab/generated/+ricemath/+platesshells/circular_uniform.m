function result = circular_uniform(plate, edge, a, q, r)
%CIRCULAR_UNIFORM The deflection, slope, moments and shear of a solid round plate under a uniform pressure.
%   result = ricemath.platesshells.circular_uniform(plate, edge, a, q, r)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   plate: [E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)
%   edge: edge code (integer scalar)
%   a: length (consistent units)
%   q: pressure (consistent units)
%   r: length (consistent units)
%
% Outputs:
%   result: struct with the fields w, slope, mr, mt, shear (the C field names).
%
% Uncertainty (optional): pass a scalar struct with the fields value and std_dev for an
% input; the plate is one struct whose fields hold 1x3 vectors. The result then holds
% one struct (value, std_dev) per output, a gradient matrix and an unavailable struct.
% A call without a struct is unchanged.
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('circular_uniform', plate, edge, a, q, r);
end
