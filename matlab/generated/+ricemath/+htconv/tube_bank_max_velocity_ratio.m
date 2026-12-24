function r = tube_bank_max_velocity_ratio(layout, st_over_d, sl_over_d)
%TUBE_BANK_MAX_VELOCITY_RATIO The largest velocity in a tube bank over the approach velocity, `V_max / V`.
%   R = TUBE_BANK_MAX_VELOCITY_RATIO(LAYOUT, ST_OVER_D, SL_OVER_D) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('tube_bank_max_velocity_ratio', layout, st_over_d, sl_over_d);
end
