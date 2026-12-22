function result = annular_uniform_edges(plate, edges, a, b, q, r)
%ANNULAR_UNIFORM_EDGES `annular_uniform_edges`: edges points to two codes; inner/outer: 0 supported, 1 clamped, 2 guided, 3 free.
%   result = ricemath.platesshells.annular_uniform_edges(plate, edges, a, b, q, r)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   plate: [E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)
%   edges: two integer edge codes: inner/outer for annular; lower/upper for Levy
%   a: length (consistent units)
%   b: length (consistent units)
%   q: pressure (consistent units)
%   r: length (consistent units)
%
% Outputs:
%   result: struct with the fields w, slope, mr, mt, shear (the C field names).
%
% Errors:
%   ricemath:platesshells:<kind> with the field and reason of the C error detail,
%   where kind is invalid_input, null_pointer, panic or unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_platesshells_call('annular_uniform_edges', plate, edges, a, b, q, r);
end
