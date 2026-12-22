function test_fin()
    % TEST_FIN Fin reference replay and invalid input checks.
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run through test with run_tests');
end

%!test
%! names = { ...
%!   'straight_fin_efficiency_adiabatic_tip', ...
%!   'straight_fin_efficiency_convective_tip', ...
%!   'pin_fin_efficiency_adiabatic_tip', ...
%!   'pin_fin_efficiency_convective_tip', ...
%!   'corrected_fin_length', ...
%!   'overall_surface_efficiency', ...
%!   'annular_fin_efficiency_adiabatic_tip', ...
%!   'annular_fin_efficiency_convective_tip'};
%! arity = [1 2 1 2 2 3 2 3];
%! for single = [false true]
%!   for file = {'fin.tsv', 'annular_fin.tsv'}
%!     path = fullfile('tests', 'data', 'fin', file{1});
%!     lines = strsplit(fileread(path), "\n");
%!     count = 0;
%!     for k = 1:numel(lines)
%!       line = lines{k};
%!       if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8) || ...
%!          strncmp(line, 'inner_mr', 8)
%!         continue;
%!       end
%!       fields = strsplit(line, "\t");
%!       annular = strcmp(file{1}, 'annular_fin.tsv');
%!       if annular
%!         name = 'annular_fin_efficiency_convective_tip';
%!       else
%!         name = fields{1};
%!         fields = fields(2:end);
%!       end
%!       idx = find(strcmp(names, name));
%!       args = num2cell(cellfun(@str2double, fields(1:arity(idx))));
%!       if single
%!         args = cellfun(@(x) cast(x, 'single'), args, 'UniformOutput', false);
%!       end
%!       oracle = str2double(fields{4});
%!       if annular
%!         tol = 2e-11;
%!         if single
%!           tol = 4e-6;
%!         end
%!       else
%!         tol = str2double(fields{5}) * 2^(-52 + 29 * single);
%!       end
%!       result = feval(['ricemath.htconv.' name], args{:});
%!       assert(abs(double(result.value) - oracle) <= tol * abs(oracle));
%!       args{1} = cast(-1, class(args{1}));
%!       failed = false;
%!       try
%!         feval(['ricemath.htconv.' name], args{:});
%!       catch err
%!         failed = strcmp(err.identifier, 'ricemath:htconv:invalid_input');
%!       end
%!       assert(failed);
%!       count = count + 1;
%!     end
%!     assert(count > 20);
%!   end
%! end

%!test
%! result = ricemath.htconv.straight_fin_efficiency_adiabatic_tip(0);
%! assert(result.value, 1);
%! result = ricemath.htconv.straight_fin_efficiency_convective_tip(0, 0);
%! assert(result.value, 1);
%! result = ricemath.htconv.pin_fin_efficiency_adiabatic_tip(0);
%! assert(result.value, 1);
%! result = ricemath.htconv.pin_fin_efficiency_convective_tip(0, 0);
%! assert(result.value, 1);
%! result = ricemath.htconv.corrected_fin_length(1, 1);
%! assert(result.value, 2);
%! result = ricemath.htconv.overall_surface_efficiency(0.5, 1, 2);
%! assert(result.value, 0.75);
%! result = ricemath.htconv.annular_fin_efficiency_adiabatic_tip(1, 1);
%! assert(result.value, 1);
%! result = ricemath.htconv.annular_fin_efficiency_convective_tip(1, 1, 1);
%! assert(result.value, 1);
