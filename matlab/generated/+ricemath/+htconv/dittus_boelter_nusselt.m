function r = dittus_boelter_nusselt(re, pr, heat_flow)
%DITTUS_BOELTER_NUSSELT Dittus-Boelter Nusselt number; `heat_flow` is 0 (to fluid) or 1 (from fluid).
%   R = DITTUS_BOELTER_NUSSELT(RE, PR, HEAT_FLOW) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('dittus_boelter_nusselt', re, pr, heat_flow);
end
