function r = unheated_start_turbulent_factor(xi_over_x)
%UNHEATED_START_TURBULENT_FACTOR unheated start turbulent factor; No range flag; returns a multiplier; 0 <= `xi_over_x` < 1.
%   R = UNHEATED_START_TURBULENT_FACTOR(XI_OVER_X) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('unheated_start_turbulent_factor', xi_over_x);
end
