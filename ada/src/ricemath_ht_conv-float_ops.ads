--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--
--  The float helpers of the Rust Float trait. The math functions come from
--  Ada.Numerics.Generic_Elementary_Functions, so the last bits can differ
--  from Rust: compare with the tolerance of the fixture row. A helper never
--  raises an exception: it gives the IEEE value (NaN or an infinity).

generic
   type Real is digits <>;
package Ricemath_Ht_Conv.Float_Ops with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is
   function From_F64 (V : Long_Float) return Real;
   function To_F64 (V : Real) return Long_Float;
   function Is_Nan (V : Real) return Boolean;
   function Is_Finite (V : Real) return Boolean;
   function Abs_Of (V : Real) return Real;
   function Sqrt (V : Real) return Real;
   function Cbrt (V : Real) return Real;
   function Powf (V, P : Real) return Real;
   function Exp (V : Real) return Real;
   function Exp_M1 (V : Real) return Real;
   function Ln (V : Real) return Real;
   function Ln_1P (V : Real) return Real;
end Ricemath_Ht_Conv.Float_Ops;
