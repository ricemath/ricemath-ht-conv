function r = mixed_convection_nusselt(nu_forced, nu_natural, exponent, assisting)
%MIXED_CONVECTION_NUSSELT Mixed convection Nusselt number; `assisting` is 0 (opposing) or 1 (assisting).
%   R = MIXED_CONVECTION_NUSSELT(NU_FORCED, NU_NATURAL, EXPONENT, ASSISTING) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('mixed_convection_nusselt', nu_forced, nu_natural, exponent, assisting);
end
