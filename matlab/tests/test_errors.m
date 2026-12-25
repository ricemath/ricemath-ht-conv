function test_errors()
    % TEST_ERRORS Octave tests of the two output forms; run by run_tests.
    %   One error per kind that the fixtures hold: InvalidInput and NoValue.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run through test_errors with run_tests');
end

%!function args = fixture_args(kind)
%!  % The inputs of the first fixture row with the error kind; the file is not edited.
%!  here = fileparts(which('run_tests'));
%!  lines = strsplit(fileread(fullfile(here, '..', '..', 'tests', 'fixtures', 'values.tsv')), "\n");
%!  lines = lines(~strncmp(lines, '#', 1));
%!  header = strsplit(lines{1}, "\t");
%!  err_col = find(strcmp(header, 'error'));
%!  args = {};
%!  for k = 2:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) >= err_col && strcmp(f{2}, '-') && strncmp(f{err_col}, kind, numel(kind))
%!      cols = f(find(strcmp(header, 'a1')):find(strcmp(header, 'a5')));
%!      args = [f(1), num2cell(str2double(cols(~strcmp(cols, '-'))))];
%!      return;
%!    end
%!  end
%!endfunction

%!test
%! args = fixture_args('InvalidInput');
%! assert(~isempty(args));
%! [r, err] = ricemath_htconv_call(args{:});
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%! assert(mod(err.status, 256), 1);
%! assert(err.status >= 256);
%! assert(~isempty(err.field));
%! assert(err.message(1:14), 'invalid input ');
%!test
%! [r, err] = ricemath_htconv_call('colburn_nusselt', -1, 0.7);
%! assert(isempty(r));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 're');
%! assert(err.message, ['invalid input re: ' err.reason]);
%!test
%! args = fixture_args('NoValue');
%! assert(~isempty(args));
%! [r, err] = ricemath_htconv_call(args{:});
%! assert(isempty(r));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(err.field, '');
%! assert(err.message, ['no value: ' err.reason]);
%!test
%! args = fixture_args('NoValue');
%! try
%!   ricemath_htconv_call(args{:});
%!   thrown = [];
%! catch caught
%!   thrown = caught;
%! end
%! assert(~isempty(thrown));
%! assert(thrown.identifier, 'ricemath:htconv:no_value');
%! assert(thrown.message(1:9), 'no value:');
%!test
%! try
%!   ricemath_htconv_call('colburn_nusselt', -1, 0.7);
%!   thrown = [];
%! catch caught
%!   thrown = caught;
%! end
%! assert(~isempty(thrown));
%! assert(thrown.identifier, 'ricemath:htconv:invalid_input');
%! assert(strncmp(thrown.message, 'invalid input re: ', 18));
%!test
%! [r, err] = ricemath_htconv_call('colburn_nusselt', 1e5, 0.7);
%! assert(isempty(err));
%! assert(isstruct(r));
%! assert(isfield(r, 'value'));
%!test
%! [r, err] = ricemath_htconv_call('colburn_nusselt', 'x', 0.7);
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%!test
%! [r, err] = ricemath_htconv_call('colburn_nusselt', single(-1), single(0.7));
%! assert(isempty(r));
%! assert(err.status, 257);

%!test
%! % The Zuber constant has no input, so no invalid input exists; it is pi/24 (about 0.1309,
%! % the value of tests/data/phase_change/phase_change.tsv) in both precisions.
%! r = ricemath.htconv.zuber_large_plate_constant();
%! assert(r.value, pi / 24, 1e-15);
%! assert(r.out_of_range, 0);
%! s = ricemath_htconv_call('zuber_large_plate_constant');
%! assert(s.value, pi / 24, 1e-15);
%! assert(ricemath_htconv_mex('zuber_large_plate_constant', true).value, pi / 24, 1e-6);
