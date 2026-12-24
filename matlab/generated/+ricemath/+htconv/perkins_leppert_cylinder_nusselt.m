function r = perkins_leppert_cylinder_nusselt(re, pr, viscosity_ratio)
%PERKINS_LEPPERT_CYLINDER_NUSSELT perkins leppert cylinder nusselt; Re from 2e3 to 1.2e5; Pr from 1 to 7.
%   R = PERKINS_LEPPERT_CYLINDER_NUSSELT(RE, PR, VISCOSITY_RATIO) calls the C library through the MEX gateway.
%
%   Inputs: real numeric arrays, broadcast; scalars expand. Dimensionless unless
%   the C header says otherwise; heat_flow, layout, assisting, rows: integer codes.
%   A single input calls the single precision export and gives single results.
%   Outputs: struct R with fields value and out_of_range, in the shape of the input.
%   A scalar struct with fields value and std_dev may replace a real input;
%   R then also has std_dev, gradient, warnings and unavailable
%   (see docs/matlab.md).
%   Errors: ricemath:htconv:<kind name> with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_htconv_call('perkins_leppert_cylinder_nusselt', re, pr, viscosity_ratio);
end
