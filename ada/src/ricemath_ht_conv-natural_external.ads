--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Natural_External with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Mean Nusselt number Nu=hL/k, Ra and Pr dimensionless. Invalid_Input:
   --  Ra >=0, Pr >0. No_Value: no finite Nu above 0. psi=(1+(a/Pr)^(9/16))^e.
   --  Plate: Nu=(0.825+0.387 Ra^(1/6)/psi(0.492,8/27))^2; flag Ra<=1e12.
   function Churchill_Chu_Vertical_Plate_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;
   --  Nu=0.68+0.670 Ra^(1/4)/psi(0.492,4/9); flag "ra" above 1e9.
   function Churchill_Chu_Vertical_Plate_Laminar_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;
   --  Nu=(0.60+0.387 Ra^(1/6)/psi(0.559,8/27))^2; flag "ra" above 1e12.
   function Churchill_Chu_Horizontal_Cylinder_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;
   --  Nu=2+0.589 Ra^(1/4)/psi(0.469,4/9); flags: Ra<=1e11, Pr>=0.7.
   function Churchill_Sphere_Natural_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;

   --  Overloads for numbers with an uncertainty (see Uncertain): the closed
   --  form gradient. The value has the bits of the plain result.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Churchill_Chu_Vertical_Plate_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Chu_Vertical_Plate_Laminar_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Chu_Horizontal_Cylinder_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Sphere_Natural_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Natural_External;
