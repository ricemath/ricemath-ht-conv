function r = zuber_critical_heat_flux(rl, rv, ml, kl, cpl, hfg, st, g, constant)
%ZUBER_CRITICAL_HEAT_FLUX Zuber critical heat flux with a given constant.
%   R = ZUBER_CRITICAL_HEAT_FLUX(RL, RV, ML, KL, CPL, HFG, ST, G, CONSTANT) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('zuber_critical_heat_flux', rl, rv, ml, kl, cpl, hfg, st, g, constant);
end
