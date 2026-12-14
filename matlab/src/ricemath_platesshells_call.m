function varargout = ricemath_platesshells_call(name, varargin)
%RICEMATH_PLATESSHELLS_CALL Call one function of the MEX gateway.
%   result = ricemath_platesshells_call(name, args...)
%
% Inputs:
%   name: function name (char) or the command 'version' or 'functions'.
%   args: the real arguments of the function, in the order of the C header.
%
% Outputs:
%   result: struct with the C field names, text for 'version', cell for 'functions'.
%
% Errors:
%   ricemath:platesshells:<kind> with the error detail of the C library.
%
% Copyright (c) 2026 Kevin J. Rice
    varargout{1} = ricemath_platesshells_mex(name, varargin{:});
end
