--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Correlation with
    SPARK_Mode => Off  --  Input and result checks use float arithmetic.
is
   use Numbers;
   function Validate
     (A, B, D      : Real_Type;
      First, Third : String := "";
      Annulus      : Boolean := False) return Estimate_Result;
   function Finish (V : Real_Type; Flag : String) return Estimate_Result;
end Ricemath_Ht_Conv.Correlation;
