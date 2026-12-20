function text = version()
%VERSION The version of the C library as text.
%   text = ricemath.platesshells.version()
%
% Inputs: none.
%
% Outputs:
%   text: version text, for example 0.1.2.
%
% Errors: none.
%
% Copyright (c) 2026 Kevin J. Rice
    text = ricemath_platesshells_call('version');
end
