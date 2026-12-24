function r = zukauskas_tube_bank_nusselt(layout, re, pr, pr_wall, st_over_sl)
%ZUKAUSKAS_TUBE_BANK_NUSSELT The mean Nusselt number of a tube bank in cross flow (Zukauskas).
%   R = ZUKAUSKAS_TUBE_BANK_NUSSELT(LAYOUT, RE, PR, PR_WALL, ST_OVER_SL) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('zukauskas_tube_bank_nusselt', layout, re, pr, pr_wall, st_over_sl);
end
