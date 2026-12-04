function test_replay()
    % TEST_REPLAY Octave replay of the fixture results of the Rust core; run by run_tests.
    %   Reads the file named by RICEMATH_HT_CONV_RESULTS: R lines and one END line.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run through test_replay with run_tests');
end

%!function path = results_path()
%!  path = getenv('RICEMATH_HT_CONV_RESULTS');
%!  if isempty(path)
%!    error('test_replay:no_results', ...
%!          'RICEMATH_HT_CONV_RESULTS is not set: it names the fixture results file');
%!  end
%!endfunction

%!function bits = hex_of(values)
%!  parts = cell(1, numel(values));
%!  for k = 1:numel(values)
%!    parts{k} = num2hex(double(values(k)));
%!  end
%!  bits = strjoin(parts, ',');
%!endfunction

%!function args = args_of(text, use_single)
%!  hexes = strsplit(text, ',');
%!  args = cell(1, numel(hexes));
%!  for k = 1:numel(hexes)
%!    args{k} = hex2num(hexes{k});
%!    if use_single
%!      args{k} = single(args{k});
%!    end
%!  end
%!endfunction

%!function why = check_line(f)
%!  % One R line: tag, type, name, row, args, status, result, field.
%!  why = '';
%!  use_single = strcmp(f{2}, 'f32');
%!  args = args_of(f{5}, use_single);
%!  status = str2double(f{6});
%!  field = f{8};
%!  if strcmp(field, '-')
%!    field = '';
%!  end
%!  [r, err] = ricemath_htconv_call(f{3}, args{:});
%!  if status == 0
%!    wrapped = feval(['ricemath.htconv.' f{3}], args{:});
%!    got = [hex_of(r.value) ',' hex_of(r.out_of_range)];
%!    if ~isempty(err) || ~strcmp(got, f{7}) || ~isequal(num2hex(double(wrapped.value)), ...
%!                                                      num2hex(double(r.value)))
%!      why = 'result bits';
%!    end
%!  elseif isempty(err) || err.status ~= status
%!    why = 'status';
%!  elseif ~strcmp(err.field, field)
%!    why = 'detail field';
%!  elseif ~strcmp(f{7}, '-') || ~isempty(r)
%!    why = 'result of an error';
%!  end
%!endfunction

%!error <RICEMATH_HT_CONV_RESULTS>
%! old = getenv('RICEMATH_HT_CONV_RESULTS');
%! setenv('RICEMATH_HT_CONV_RESULTS', '');
%! cleanup = onCleanup(@() setenv('RICEMATH_HT_CONV_RESULTS', old));
%! results_path();

%!test
%! tic();
%! lines = strsplit(fileread(results_path()), "\n");
%! lines = lines(~cellfun(@isempty, lines));
%! seen = {};
%! counts = struct('f64', 0, 'f32', 0);
%! diffs = {};
%! total = 0;
%! stated = -1;
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if strncmp(lines{k}, 'END ', 4)
%!     stated = str2double(lines{k}(5:end));
%!     continue;
%!   end
%!   assert(strcmp(f{1}, 'R') && numel(f) == 8, 'bad line %d', k);
%!   total = total + 1;
%!   counts.(f{2}) = counts.(f{2}) + 1;
%!   seen{end + 1} = f{3};
%!   why = check_line(f);
%!   if ~isempty(why)
%!     diffs{end + 1} = sprintf('line %d (%s) %s: %s', k, f{4}, f{3}, why);
%!   end
%! end
%! printf('replayed %d lines (f64 %d, f32 %d), %d differences, %.1f s\n', total, ...
%!        counts.f64, counts.f32, numel(diffs), toc());
%! printf('%s\n', diffs{1:min(10, numel(diffs))});
%! assert(numel(diffs), 0);
%! assert(total, stated, 'the count differs from END');
%! names = ricemath_htconv_mex('functions');
%! % The results file holds the two values files only; the other bound functions
%! % have rows in the data files that the gate does not write to this file.
%! assert(all(ismember(unique(seen), names)), 'a result line names an unbound function');
%! missing = setdiff(names, seen);
%! printf('%d bound functions without a line in the results file\n', numel(missing));
%! assert(numel(unique(seen)) > 0);
