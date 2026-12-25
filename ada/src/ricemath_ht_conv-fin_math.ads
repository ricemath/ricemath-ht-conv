--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package Ricemath_Ht_Conv.Fin_Math
  with
    SPARK_Mode =>
      Off  --  Scaled Bessel and Taylor series use float arithmetic.
is
   function Annular (Xi, Xo, B : Long_Float) return Long_Float;

   type Slope is array (1 .. 3) of Long_Float;
   --  The efficiency of Annular and its slope for Xi, Xo and B, by forward
   --  derivative numbers. Use_Short selects the short-gap series or the
   --  Bessel form (both are the same function; they meet at the seam).
   procedure Annular_Slope
     (Xi, Xo, B : Long_Float;
      Use_Short : Boolean;
      Value     : out Long_Float;
      G         : out Slope);
end Ricemath_Ht_Conv.Fin_Math;
