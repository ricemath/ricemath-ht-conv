function r = swamee_jain_friction_factor(re, rel_roughness)
%SWAMEE_JAIN_FRICTION_FACTOR Swamee-Jain friction factor for a rough tube.
%   R = SWAMEE_JAIN_FRICTION_FACTOR(RE, REL_ROUGHNESS) calls the C library through the MEX gateway.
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
    r = ricemath_htconv_call('swamee_jain_friction_factor', re, rel_roughness);
end
