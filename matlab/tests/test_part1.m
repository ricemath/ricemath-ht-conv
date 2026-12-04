function test_part1()
%TEST_PART1 Octave tests of the gateway and the generated wrappers; run by run_tests.
%
%   Copyright (c) 2026 Kevin J. Rice
    disp('run through test_part1 with run_tests');
end

% Expected bits below come from one run of the Rust example fixture_results.

%!test
%! r = ricemath.htconv.dittus_boelter_nusselt(1, hex2num('3f50624dd2f1a9fc'), 0);
%! assert(num2hex(r.value), '3f57c6c82ab5b69e');
%! assert(r.out_of_range, 1);

%!test
%! r = ricemath.htconv.colburn_nusselt(hex2num('408f400000000000'), hex2num('3fe6666666666666'));
%! assert(num2hex(r.value), '401484d5e7b5a3fa');

%!test
%! x = hex2num('3f847ae147ae147b');
%! r = ricemath.htconv.hausen_nusselt(1, x, x);
%! assert(num2hex(r.value), '400d47b194fa2781');
%! assert(r.out_of_range, 0);

%!test
%! re = [1000, 2000; 3000, 4000];
%! r = ricemath.htconv.colburn_nusselt(re, 0.7);
%! assert(size(r.value), [2 2]);
%! assert(size(r.out_of_range), [2 2]);
%! assert(isa(r.value, 'double'));

%!test
%! r = ricemath.htconv.colburn_nusselt(single([1000; 5000]), single(0.7));
%! assert(isa(r.value, 'single'));
%! assert(size(r.value), [2 1]);

%!test
%! ok = false;
%! try
%!   ricemath.htconv.colburn_nusselt(-1, 0.7);
%! catch err
%!   ok = strcmp(err.identifier, 'ricemath:htconv:invalid_input');
%! end
%! assert(ok);

%!test
%! text = fileread(fullfile(fileparts(mfilename('fullpath')), '..', '..', 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'lineanchors', 'once');
%! assert(ricemath.htconv.version(), tok{1});

%!test
%! names = ricemath_htconv_mex('functions');
%! assert(numel(names), 54);
%! for k = 1:numel(names)
%!   assert(exist(['ricemath.htconv.' names{k}]) > 0 || ...
%!          ~isempty(which(['ricemath.htconv.' names{k}])));
%! end
