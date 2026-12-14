function result = navier_patch(plate, size, q, patch, at, terms)
%NAVIER_PATCH Simply supported rectangular plate under pressure on a patch [xi, eta, u, v].
%   result = ricemath.platesshells.navier_patch(plate, size, q, patch, at, terms)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   plate: [E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)
%   size: [lx, ly]: plate sides (1x2 real)
%   q: pressure (consistent units)
%   patch: [xi, eta, u, v]: patch (1x4 real)
%   at: [x, y]: point (1x2 real)
%   terms: number of series terms (integer scalar)
%
% Outputs:
%   result: struct with the fields w, mx, my, mxy (the C field names).
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('navier_patch', plate, size, q, patch, at, terms);
end
