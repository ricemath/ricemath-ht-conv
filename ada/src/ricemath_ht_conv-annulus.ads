--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Annulus with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Inputs and k_eff/k are dimensionless; ra uses the gap, r=Do/Di.
   --  Invalid_Input: first nonfinite input or ra<0, pr<=0, r<=1.
   --  No_Value: nonpositive or nonfinite output. x=(r-1)/2.
   --  k_eff/k=0.386 (Pr/(0.861+Pr))^0.25 Ra_c^0.25,
   --  Ra_c=ln(r)^4 ra/(x^3 (1+r^-0.6)^5); Ra_c in [1e2,1e7].
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result;
   --  k_eff/k=0.74 (Pr/(0.861+Pr))^0.25 Ra_s^0.25,
   --  Ra_s=x ra/(r^4 (1+r^-1.4)^5); Ra_s in [1e2,1e4].
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result;

   --  Overloads for numbers with an uncertainty (see Uncertain). The gradient
   --  is the closed form. The range note of Ra_c and Ra_s is not given here.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : U.Measured;
      Corr                   : U.Correlation := U.No_Correlation)
      return U.Result;
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : U.Measured;
      Corr                   : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Annulus;
