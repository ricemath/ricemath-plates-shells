function result = ellipsoid_pressure(p, a, b, phi)
%ELLIPSOID_PRESSURE Membrane forces of an ellipsoid of revolution under pressure.
%   result = ricemath.platesshells.ellipsoid_pressure(p, a, b, phi)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   p: pressure or force (consistent units)
%   a: length (consistent units)
%   b: length (consistent units)
%   phi: angle in radian
%
% Outputs:
%   result: struct with the fields n_meridian, n_hoop (the C field names).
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
    result = ricemath_platesshells_call('ellipsoid_pressure', p, a, b, phi);
end
