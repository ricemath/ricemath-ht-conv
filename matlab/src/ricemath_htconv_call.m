function r = ricemath_htconv_call(name, varargin)
    % RICEMATH_HTCONV_CALL Call one function of the C library through the MEX gateway.
    %   R = RICEMATH_HTCONV_CALL(NAME, ARG1, ...) checks the inputs, picks the single
    %   precision export when any input is single, and calls ricemath_htconv_mex.
    %   Outputs: struct R with the fields value and out_of_range.
    %   Errors: ricemath:htconv:<kind name> with the error detail text.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    use_single = false;
    for k = 1:numel(varargin)
        a = varargin{k};
        if ~((isnumeric(a) || islogical(a)) && isreal(a))
            error('ricemath:htconv:invalid_input', 'input %d must be a real numeric array', k);
        end
        use_single = use_single || isa(a, 'single');
        varargin{k} = double(a);
    end
    r = ricemath_htconv_mex(name, use_single, varargin{:});
    if use_single
        r.value = single(r.value);
    end
end
