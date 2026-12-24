function [r, err] = ricemath_htconv_call(name, varargin)
    % RICEMATH_HTCONV_CALL Call one function of the C library through the MEX gateway.
    %   R = RICEMATH_HTCONV_CALL(NAME, ARG1, ...) checks the inputs, picks the single
    %   precision export when any input is single, and calls ricemath_htconv_mex.
    %   Outputs: struct R with the fields value and out_of_range.
    %   A scalar struct with the fields value and std_dev may replace a real input (not a fixed
    %   choice). R then also has std_dev, gradient, warnings and unavailable. Structs are
    %   inspected only after the numeric check finds a non-number.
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
            r = call_measured(name, args);
            return
        end
        use_single = use_single || isa(a, 'single');
        args{k} = double(a);
    end
    r = ricemath_htconv_mex(name, use_single, args{:});
    if use_single
        r.value = single(r.value);
    end
end

function r = call_measured(name, args)
    % Measured call: numbers and scalar structs with value and std_dev, in the plain order.
    names = argument_names(name);
    if numel(names) ~= numel(args) + 1
        error('ricemath:htconv:invalid_input', 'wrong number of arguments');
    end
    fixed = ismember(names(1:end - 1), {'heat_flow', 'layout', 'assisting', 'rows'});
    values = cell(1, numel(args));
    sds = cell(1, numel(args));
    for k = 1:numel(args)
        [values{k}, sds{k}] = read_measured(args{k}, names{k}, fixed(k));
    end
    plain = ricemath_htconv_mex(name, false, values{:});
    m = ricemath_htconv_mex('measured', name, values{:}, sds{:});
    inputs = names(1:end - 1);
    inputs = inputs(~fixed);
    kind = mod(m.note, 256);
    position = floor(m.note / 256);
    input = '';
    if position > 0
        input = inputs{position};
    end
    warnings = struct('kind', {}, 'input', {});
    if kind == 1
        warnings = struct('kind', 'near_limit', 'input', input);
        warning('ricemath:htconv:near_limit', 'htconv %s: near_limit on input %s', name, input);
    elseif kind == 2
        error('ricemath:htconv:no_value', 'no usable output: seam jump near input %s', input);
    end
    r = struct('value', m.value, 'std_dev', m.std_dev, 'gradient', m.gradient, ...
               'out_of_range', plain.out_of_range, 'warnings', warnings, 'unavailable', struct());
end

function [v, s] = read_measured(a, input, is_fixed)
    s = 0;
    if (isnumeric(a) || islogical(a)) && isreal(a) && isscalar(a)
        v = double(a);
    elseif isstruct(a) && ~isscalar(a)
        error('ricemath:htconv:invalid_input', '%s: struct arrays are not accepted', input);
    elseif isstruct(a) && ~is_fixed && isfield(a, 'value') && isfield(a, 'std_dev') ...
            && numel(fieldnames(a)) == 2
        [v, s] = read_fields(a, input);
    else
        error('ricemath:htconv:invalid_input', ...
              '%s: an argument must be a real number or a scalar struct with value and std_dev', ...
              input);
    end
end

function [v, s] = read_fields(a, input)
    v = a.value;
    s = a.std_dev;
    if ~(isnumeric(v) && isreal(v) && isscalar(v))
        error('ricemath:htconv:invalid_input', '%s: value must be a real number', input);
    end
    if ~(isnumeric(s) && isreal(s) && isscalar(s))
        error('ricemath:htconv:bad_std_dev', '%s.std_dev: std_dev must be a real number', input);
    end
    v = double(v);
    s = double(s);
end

function err = status_struct(name, caught)
    % The gateway message is "<field>: <reason>"; the status is kind + 256 * (k + 1).
    kinds = {'ok', 'invalid_input', 'no_value', 'out_of_range', 'null_pointer', 'panic', ...
             'unknown_error', 'bad_std_dev', 'bad_correlation'};
    kind_name = caught.identifier(17:end);
    kind = find(strcmp(kinds, kind_name)) - 1;
    if isempty(kind)
        kind = 6;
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
    position = find(strcmp(argument_names(name), regexprep(parts{1}, '\.std_dev$', '')));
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
        case {'bad_std_dev', 'bad_correlation'}
            text = sprintf('%s: %s', field, reason);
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
