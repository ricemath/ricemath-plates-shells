function result = conical_roof_weight(g, alpha, s)
%CONICAL_ROOF_WEIGHT Conical roof membrane forces under weight per shell area.
%   result = ricemath.platesshells.conical_roof_weight(g, alpha, s)
%
% Inputs (real arrays; scalar inputs broadcast, the shape of an array input is kept;
% single input calls the single precision export and gives single):
%   g: load per shell area (consistent units)
%   alpha: angle in radian
%   s: length or load per area (consistent units)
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
    result = ricemath_platesshells_call('conical_roof_weight', g, alpha, s);
end
