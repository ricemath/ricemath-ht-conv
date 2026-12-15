--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Correlation with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   type Model is
     (Ac,
      Asph,
      Cb,
      Z,
      Wh,
      Fa,
      Pl,
      Sg,
      Ho,
      Gd,
      Ca,
      Me,
      Ll,
      La,
      Tl,
      Mix,
      Co,
      Lq,
      Tq,
      Cq);
   function Evaluate (Id : Model; A, B, D : Real_Type) return Estimate_Result;
   function Factor (R : Real_Type; P, Q : Long_Float) return Scalar_Result;
end Ricemath_Ht_Conv.Correlation;
