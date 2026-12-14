function result = levy_clamped(plate, size, q, at, terms)
%LEVY_CLAMPED Rectangular plate, two opposite edges simply supported and two clamped, uniform pressure.
%   result = ricemath.platesshells.levy_clamped(plate, size, q, at, terms)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   plate: [E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)
%   size: [lx, ly]: plate sides (1x2 real)
%   q: pressure (consistent units)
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
    result = ricemath_platesshells_call('levy_clamped', plate, size, q, at, terms);
end
