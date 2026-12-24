function r = macgregor_emery_vertical_enclosure_nusselt(ra, pr, h_over_l)
%MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT MacGregor-Emery's vertical cavity Nusselt number, `0.42 Ra^(1/4) Pr^0.012 / (H/L)^0.3`.
%   R = MACGREGOR_EMERY_VERTICAL_ENCLOSURE_NUSSELT(RA, PR, H_OVER_L) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('macgregor_emery_vertical_enclosure_nusselt', ra, pr, h_over_l);
end
