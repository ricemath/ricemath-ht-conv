function r = rohsenow_excess_temperature(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux)
%ROHSENOW_EXCESS_TEMPERATURE Rohsenow wall excess temperature for a given heat flux.
%   R = ROHSENOW_EXCESS_TEMPERATURE(RL, RV, ML, KL, CPL, HFG, ST, G, CSF, N, HEAT_FLUX) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('rohsenow_excess_temperature', rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux);
end
