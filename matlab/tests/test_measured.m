function test_measured()
    % TEST_MEASURED Octave tests of measured calls: scalar structs with value and std_dev.
    %   Reference rows come from tests/data/uncertain_reference.tsv.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run through test_measured with run_tests');
end

%!function c = fixed_code(word)
%!  % The code of a fixed choice word of the reference file.
%!  words = {'to_fluid', 'from_fluid', 'opposing', 'assisting', 'aligned', 'staggered'};
%!  codes = [0, 1, 0, 1, 0, 1];
%!  c = codes(strcmp(words, word));
%!endfunction

%!function [args, measured] = row_args(entry, reals, std_dev)
%!  % The call arguments of a reference row: a fixed choice goes in the place of its name.
%!  parts = strsplit(entry, ':');
%!  file = which(['ricemath.htconv.' parts{1}]);
%!  line = strtok(fileread(file), char(10));
%!  tok = regexp(line, '\(([^)]*)\)', 'tokens', 'once');
%!  names = strsplit(strrep(tok{1}, ' ', ''), ',');
%!  is_fixed = ismember(names, {'heat_flow', 'layout', 'assisting'});
%!  args = cell(1, numel(names));
%!  measured = cell(1, numel(names));
%!  k = 0;
%!  for j = 1:numel(names)
%!    if is_fixed(j)
%!      args{j} = fixed_code(parts{2});
%!      measured{j} = args{j};
%!    else
%!      k = k + 1;
%!      args{j} = reals(k);
%!      measured{j} = struct('value', reals(k), 'std_dev', std_dev(k));
%!    end
%!  end
%!endfunction

%!function rows = reference()
%!  here = fileparts(which('run_tests'));
%!  lines = strsplit(fileread(fullfile(here, '..', '..', 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%!  rows = {};
%!  for k = 2:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) == 4
%!      rows(end + 1, :) = {f{1}, str2double(strsplit(f{2}, ',')), str2double(strsplit(f{4}, ','))};
%!    end
%!  end
%!endfunction

%!test
%! % Plain calls keep their result fields and bits.
%! r = ricemath.htconv.colburn_nusselt(hex2num('408f400000000000'), hex2num('3fe6666666666666'));
%! assert(fieldnames(r), {'value'; 'out_of_range'});
%! assert(num2hex(r.value), '401484d5e7b5a3fa');

%!test
%! % Every reference row, exact structs: gradient agrees, value is the plain value bit for bit.
%! warning('off', 'ricemath:htconv:near_limit');
%! rows = reference();
%! assert(size(rows, 1) >= 100);
%! for k = 1:size(rows, 1)
%!   parts = strsplit(rows{k, 1}, ':');
%!   [args, measured] = row_args(rows{k, 1}, rows{k, 2}, zeros(1, numel(rows{k, 2})));
%!   plain = ricemath.htconv.(parts{1})(args{:});
%!   r = ricemath.htconv.(parts{1})(measured{:});
%!   assert(strcmp(num2hex(r.value), num2hex(plain.value)), rows{k, 1});
%!   assert(r.std_dev == 0, rows{k, 1});
%!   assert(r.gradient(:)', rows{k, 3}, -1e-9);
%! end

%!test
%! % Independent variance: the sum of the squared gradient-weighted deviations; an exact input adds 0.
%! sd = [10, 0.001];
%! r = ricemath.htconv.churchill_bernstein_cylinder_nusselt(struct('value', 5000, 'std_dev', sd(1)), ...
%!                                                         struct('value', 0.7, 'std_dev', sd(2)));
%! assert(r.std_dev, sqrt(sum((r.gradient(:)' .* sd) .^ 2)), -1e-12);
%! one = ricemath.htconv.churchill_bernstein_cylinder_nusselt(struct('value', 5000, 'std_dev', sd(1)), 0.7);
%! assert(one.std_dev, abs(one.gradient(1)) * sd(1), -1e-12);

%!function expect_error(f, id, text)
%!  try
%!    f();
%!  catch err
%!    assert(err.identifier, id);
%!    assert(~isempty(strfind(err.message, text)), err.message);
%!    return
%!  end
%!  error('test:none', 'no error was raised');
%!endfunction

%!test
%! % Invalid measurements raise errors that name the reason.
%! for sd = [-1, Inf, NaN]
%!   expect_error(@() ricemath.htconv.colburn_nusselt(struct('value', 5000, 'std_dev', sd), 0.7), ...
%!                'ricemath:htconv:bad_std_dev', 're.std_dev');
%! end
%! expect_error(@() ricemath.htconv.colburn_nusselt(struct('value', {1000, 2000}, 'std_dev', 1), 0.7), ...
%!              'ricemath:htconv:invalid_input', 'struct arrays');
%! expect_error(@() ricemath.htconv.colburn_nusselt(struct('value', -5, 'std_dev', 1), 0.7), ...
%!              'ricemath:htconv:invalid_input', 're');
%! expect_error(@() ricemath.htconv.colburn_nusselt(struct('value', 5, 'std_dev', 1, 'x', 1), 0.7), ...
%!              'ricemath:htconv:invalid_input', 're');

%!test
%! % An input whose two-deviation interval leaves its range gives the result and the warning.
%! lastwarn('');
%! r = ricemath.htconv.flat_plate_laminar_local_nusselt(struct('value', 4.9e5, 'std_dev', 1e4), 0.7);
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:htconv:near_limit');
%! assert(~isempty(strfind(msg, 're')));
%! assert(r.warnings.input, 're');
%! assert(r.value > 0);

%!test
%! % A corner returns the result with the warning and a deviation from the gradients.
%! lastwarn('');
%! r = ricemath.htconv.annular_fin_efficiency_adiabatic_tip(struct('value', 1.0, 'std_dev', 1e-3), ...
%!                                                         struct('value', 1.01, 'std_dev', 1e-3));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:htconv:near_limit');
%! assert(r.std_dev > 0);
%! assert(numel(r.gradient), 2);

%!test
%! % A jump with no usable output raises an error; away from it the call works.
%! expect_error(@() ricemath.htconv.horizontal_plate_upper_hot_nusselt(struct('value', 1e7, 'std_dev', 1e5)), ...
%!              'ricemath:htconv:no_value', 'jump');
%! r = ricemath.htconv.horizontal_plate_upper_hot_nusselt(struct('value', 2e7, 'std_dev', 1e4));
%! assert(r.std_dev > 0);

%!test
%! % A fixed choice stays a plain number; a struct there is an error.
%! r = ricemath.htconv.dittus_boelter_nusselt(struct('value', 30000, 'std_dev', 10), 0.9, 1);
%! assert(numel(r.gradient), 2);
%! expect_error(@() ricemath.htconv.dittus_boelter_nusselt(30000, 0.9, struct('value', 1, 'std_dev', 0)), ...
%!              'ricemath:htconv:invalid_input', 'heat_flow');
%! [r, e] = ricemath_htconv_call('colburn_nusselt', struct('value', 5000, 'std_dev', -1), 0.7);
%! assert(isempty(r));
%! assert(e.kind_name, 'bad_std_dev');
