--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Correlation with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   type Model is
     (Cylinders,
      Spheres,
      Bernstein,
      Zukauskas,
      Whitaker,
      Fand,
      Perkins,
      Goldstein);
   function Evaluate (Id : Model; A, B, D : Real_Type) return Estimate_Result;
end Ricemath_Ht_Conv.Correlation;
