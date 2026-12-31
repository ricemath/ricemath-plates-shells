function varargout = ricemath_platesshells_call(name, varargin)
    % RICEMATH_PLATESSHELLS_CALL Call one function of the MEX gateway.
    %   result = ricemath_platesshells_call(name, args...)
    %   [result, err] = ricemath_platesshells_call(name, args...)
    %
    % Inputs:
    %   name: function name (char) or the command 'version' or 'functions'.
    %   args: arguments in the generated wrapper order, including function handles.
    %
    % Outputs:
    %   result: struct with the C field names, text for 'version', cell for 'functions';
    %     [] when a C status stops the call in the two-output form.
    %   err: [] on success; else a struct with status, kind_name, message and the set
    %     detail fields (field, reason, argument_index).
    %
    % Errors:
    %   One output: ricemath:platesshells:<kind> with the text "invalid input <field>: <reason>".
    %   Two outputs: no error for a C status.
    %
    % Copyright (c) 2026 Kevin J. Rice
    err = [];
    callback_error = [];
    term = [];
    if any(strcmp(name, {'series_sum_st', 'series_sum_aitken'})) && ...
            numel(varargin) == 3 && isa(varargin{3}, 'function_handle')
        term = varargin{3};
        varargin{3} = @evaluate_term;
    end
    try
        varargout{1} = ricemath_platesshells_mex(name, varargin{:});
    catch caught
        if ~isempty(callback_error)
            rethrow(callback_error);
        end
        prefix = 'ricemath:platesshells:';
        if ~strncmp(caught.identifier, prefix, numel(prefix))
            rethrow(caught);
        end
        err = detail_of(caught.identifier(numel(prefix) + 1:end), caught.message);
        if nargout < 2
            error(caught.identifier, '%s', err.message);
        end
        varargout{1} = [];
    end
    if nargout > 1
        varargout{2} = err;
    end

    function value = evaluate_term(k)
        % Preserve the original exception because Octave traps replace its details.
        try
            value = feval(term, k);
        catch caught_term
            callback_error = caught_term;
            rethrow(caught_term);
        end
    end

end

function err = detail_of(kind, text)
    % DETAIL_OF Build the error struct from the kind name and the gateway text.
    kinds = {'invalid_input', 'null_pointer', 'panic', 'unknown_error'};
    code = find(strcmp(kind, kinds));
    if isempty(code)
        code = numel(kinds);
    end
    text = regexprep(text, '^ricemath_platesshells_mex: ', '');
    tok = regexp(text, '^(.*?): (.*) \(argument index (-?\d+)\)$', 'tokens', 'once');
    err = struct('status', code, 'kind_name', kind, 'message', text);
    if isempty(tok)
        return
    end
    index = str2double(tok{3});
    err.status = code + (index + 1) * 256;
    err.field = tok{1};
    err.reason = tok{2};
    err.argument_index = index;
    err.message = sprintf('%s %s: %s', strrep(kind, '_', ' '), tok{1}, tok{2});
end
