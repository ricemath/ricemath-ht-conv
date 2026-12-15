--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Internal_Laminar with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  All inputs are dimensionless and finite: Re, Pr > 0, D/L >= 0.
   --  Invalid_Input: first bad input in argument order. No_Value: Nu not
   --  finite or <= 0. Nu = 3.66 + 0.0668 Gz/(1+0.04 Gz^(2/3)), Gz=(D/L)Re Pr.
   --  Flag "re" above 2300.
   function Hausen_Nusselt
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result;
   --  Nu = 1.86 Gz^(1/3) (mu/mu_w)^0.14. Flags: re <= 2300, pr in
   --  [0.48,16700], viscosity_ratio in [0.0044,9.75], gz >= 2.
   --  No_Value at D/L = 0.
   function Sieder_Tate_Laminar_Nusselt
     (Re, Pr, D_Over_L, Viscosity_Ratio : Real_Type) return Estimate_Result;
   --  VDI mean Nu, cube-sum form with 3.66, 0.7 and Gz terms.
   --  Flags: re <= 2300, pr in [0.1,1000].
   function Vdi_Laminar_Mean_Nusselt_T
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result;
   --  Shah mean Nu by pieces of x=1/Gz; flag "re" above 2300.
   function Shah_Entry_Mean_Nusselt_T
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result;
   --  Aspect (short/long side) in [0,1]; Nu = 7.541 (1 + a poly).
   function Shah_London_Rectangular_Nusselt_T
     (Aspect : Real_Type) return Estimate_Result;
   --  Same input; Nu = 8.235 (1 + a poly).
   function Shah_London_Rectangular_Nusselt_H1
     (Aspect : Real_Type) return Estimate_Result;
   --  D = 2 w h/(w+h), in the length unit of w and h (both > 0).
   --  No_Value when D is not finite and above 0.
   function Rectangular_Hydraulic_Diameter
     (Width, Height : Real_Type) return Scalar_Result;
end Ricemath_Ht_Conv.Internal_Laminar;
