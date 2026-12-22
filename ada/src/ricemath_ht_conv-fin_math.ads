--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package Ricemath_Ht_Conv.Fin_Math
  with
    SPARK_Mode =>
      Off  --  Scaled Bessel and Taylor series use float arithmetic.
is
   function Annular (Xi, Xo, B : Long_Float) return Long_Float;
end Ricemath_Ht_Conv.Fin_Math;
