function [r, err] = ricemath_htconv_call(name, varargin)
    % RICEMATH_HTCONV_CALL Call one function of the C library through the MEX gateway.
    %   R = RICEMATH_HTCONV_CALL(NAME, ARG1, ...) checks the inputs, picks the single
    %   precision export when any input is single, and calls ricemath_htconv_mex.
    %   Outputs: struct R with the fields value and out_of_range.
    %   Errors: ricemath:htconv:<kind name> with the error detail text.
    %
    %   [R, ERR] = RICEMATH_HTCONV_CALL(NAME, ...) never throws for a C status.
    %   On a status, R is [] and ERR is a struct with the fields status, kind_name,
    %   message, field and reason (the detail fields that this version sets).
    %   On success ERR is [].
    %
    %   Copyright (c) 2026 Kevin J. Rice
    err = [];
    try
        r = call_gateway(name, varargin);
    catch caught
        if ~strncmp(caught.identifier, 'ricemath:htconv:', 16)
            rethrow(caught);
        end
        err = status_struct(name, caught);
        if nargout < 2
            error(err.identifier, '%s', err.message);
        end
        r = [];
        err = rmfield(err, 'identifier');
    end
end

function r = call_gateway(name, args)
    use_single = false;
    for k = 1:numel(args)
        a = args{k};
        if ~((isnumeric(a) || islogical(a)) && isreal(a))
            error('ricemath:htconv:invalid_input', 'input %d must be a real numeric array', k);
        end
        use_single = use_single || isa(a, 'single');
        args{k} = double(a);
    end
    r = ricemath_htconv_mex(name, use_single, args{:});
    if use_single
        r.value = single(r.value);
    end
end

function err = status_struct(name, caught)
    % The gateway message is "<field>: <reason>"; the status is kind + 256 * (k + 1).
    kinds = {'ok', 'invalid_input', 'no_value', 'out_of_range', 'null_pointer', 'panic', ...
             'unknown_error'};
    kind_name = caught.identifier(17:end);
    kind = find(strcmp(kinds, kind_name)) - 1;
    if isempty(kind)
        kind = numel(kinds) - 1;
    end
    message = regexprep(caught.message, '^ricemath_htconv_mex: ', '');
    separator = strfind(message, ': ');
    parts = {'', message};
    if ~isempty(separator)
        parts = {message(1:separator(1) - 1), message(separator(1) + 2:end)};
    end
    if isempty(parts{1})
        parts{1} = '';
    end
    position = find(strcmp(argument_names(name), parts{1}));
    status = kind;
    if ~isempty(position)
        status = kind + 256 * position(1);
    end
    err = struct('identifier', caught.identifier, 'status', status, 'kind_name', kind_name, ...
                 'message', display_text(kind_name, parts{1}, parts{2}), ...
                 'field', parts{1}, 'reason', parts{2});
end

function text = display_text(kind_name, field, reason)
    % The words of the Display text of the Rust core error.
    switch kind_name
        case 'invalid_input'
            text = sprintf('invalid input %s: %s', field, reason);
        case 'no_value'
            text = sprintf('no value: %s', reason);
        case 'out_of_range'
            text = sprintf('%s is outside the validity range of the correlation', field);
        otherwise
            text = reason;
    end
end

function names = argument_names(name)
    % Argument names, with out last, from the first line of the generated wrapper.
    names = {};
    file = which(['ricemath.htconv.' name]);
    if isempty(file)
        return
    end
    line = strtok(fileread(file), char(10));
    tok = regexp(line, '\(([^)]*)\)', 'tokens', 'once');
    if ~isempty(tok) && ~isempty(strtrim(tok{1}))
        names = [strsplit(strrep(tok{1}, ' ', ''), ','), {'out'}];
    end
end
