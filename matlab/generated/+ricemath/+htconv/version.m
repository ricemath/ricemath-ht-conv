function v = version()
%VERSION Version of the core crate, a character vector.
%   V = VERSION() returns the version text of the C library.
%   Errors: none.
%
%   Copyright (c) 2026 Kevin J. Rice
    v = ricemath_htconv_mex('version');
end
