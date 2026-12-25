function result = circular_offcentre(plate, edge, a, p, c, at, terms)
%CIRCULAR_OFFCENTRE Circular plate under one off-centre force; at is [r, theta]; returns w, mr, mt, mrt.
%   result = ricemath.platesshells.circular_offcentre(plate, edge, a, p, c, at, terms)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   plate: [E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)
%   edge: edge code (integer scalar)
%   a: length (consistent units)
%   p: pressure or force (consistent units)
%   c: length (consistent units)
%   at: [x, y]: point (1x2 real)
%   terms: number of series terms (integer scalar)
%
% Outputs:
%   result: struct with the fields w, mr, mt, mrt (the C field names).
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('circular_offcentre', plate, edge, a, p, c, at, terms);
end
