% EXAMPLE Typical dimensionless convection calls and the two-output error form.
%   Copyright (c) 2026 Kevin J. Rice
r = ricemath.htconv.colburn_nusselt(5e4, 3);
fprintf('colburn %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.churchill_bernstein_cylinder_nusselt(1e4, 0.7);
fprintf('cylinder %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.churchill_chu_vertical_plate_nusselt(1e8, 0.7);
fprintf('vertical_plate %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.zukauskas_row_correction(1, 5);
fprintf('row_factor %.12g range %.12g\n', r.value, r.out_of_range);
r = ricemath.htconv.hausen_nusselt(single(1000), single(7), single(0.01));
fprintf('hausen_single %.12g range %.12g\n', r.value, r.out_of_range);
[r, err] = ricemath_htconv_call('colburn_nusselt', -1, 3);
fprintf('error %.12g %s %s empty %.12g\n', ...
        err.status, err.kind_name, err.field, isempty(r));
