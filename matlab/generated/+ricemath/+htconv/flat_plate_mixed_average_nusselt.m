function r = flat_plate_mixed_average_nusselt(re, pr, re_c)
%FLAT_PLATE_MIXED_AVERAGE_NUSSELT The mixed mean Nusselt number, `Nu_L = (0.037 Re_L^0.8 - A) Pr^(1/3)`
%   R = FLAT_PLATE_MIXED_AVERAGE_NUSSELT(RE, PR, RE_C) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('flat_plate_mixed_average_nusselt', re, pr, re_c);
end
