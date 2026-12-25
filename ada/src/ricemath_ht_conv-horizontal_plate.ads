--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Horizontal_Plate with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  McAdams, hot surface up: Nu=0.54 Ra^(1/4) for Ra<=1e7, else
   --  0.15 Ra^(1/3). Ra is dimensionless, based on L=A/P. Flag "ra"
   --  outside [1e4,1e11]. Invalid_Input "ra": nonfinite or <0.
   --  No_Value: Nu not finite or not above 0 (for Ra=0).
   function Horizontal_Plate_Upper_Hot_Nusselt
     (Ra : Real_Type) return Estimate_Result;
   --  McAdams, hot surface down: Nu=0.27 Ra^(1/4). Flag "ra" outside
   --  [1e5,1e10]. Errors as for the upper-hot function.
   function Horizontal_Plate_Lower_Hot_Nusselt
     (Ra : Real_Type) return Estimate_Result;
   --  Measured form of the lower-hot function (Nu=0.27 Ra^(1/4)). The upper-hot
   --  function has a seam at Ra=1e7 and has no Ada Measured form yet.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Horizontal_Plate_Lower_Hot_Nusselt
     (Ra : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Horizontal_Plate;
