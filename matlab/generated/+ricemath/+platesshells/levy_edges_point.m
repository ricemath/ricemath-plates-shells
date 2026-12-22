function result = levy_edges_point(plate, edges, size, p, load_at, at, terms)
%LEVY_EDGES_POINT `levy_edges_point`: edges points to two codes; lower/upper: 0 supported, 1 clamped, 2 free.
%   result = ricemath.platesshells.levy_edges_point(plate, edges, size, p, load_at, at, terms)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   plate: [E, h, nu]: Young modulus, thickness, Poisson ratio (1x3 real)
%   edges: two integer edge codes: inner/outer for annular; lower/upper for Levy
%   size: [lx, ly]: plate sides (1x2 real)
%   p: pressure or force (consistent units)
%   load_at: [x, y]: interior load point (1x2 real)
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
    result = ricemath_platesshells_call('levy_edges_point', plate, edges, size, p, load_at, at, terms);
end
