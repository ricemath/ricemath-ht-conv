--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Annulus with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Dimensionless k_eff/k = 0.386 (Pr/(0.861+Pr))^0.25 Ra_c^0.25.
   --  Ra_c = ln(r)^4 ra / (x^3 (1+r^-0.6)^5), x=(r-1)/2, r=Do/Di.
   --  ra uses the gap; range 1e2 <= Ra_c <= 1e7 flags ra.
   --  Invalid_Input: finite ra >= 0, pr > 0, diameter_ratio > 1 required,
   --  checked in that order. No_Value: output is not finite and positive.
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result;

   --  Dimensionless k_eff/k = 0.74 (Pr/(0.861+Pr))^0.25 Ra_s^0.25.
   --  Ra_s = x ra / (r^4 (1+r^-1.4)^5), x=(r-1)/2, r=Do/Di.
   --  ra uses the gap; range 1e2 <= Ra_s <= 1e4 flags ra.
   --  Invalid_Input: finite ra >= 0, pr > 0, diameter_ratio > 1 required,
   --  checked in that order. No_Value: output is not finite and positive.
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result;
end Ricemath_Ht_Conv.Annulus;
