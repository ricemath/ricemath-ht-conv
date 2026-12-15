--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--
--  Shared input check, range test and result step of the one-correlation
--  modules (the Rust check_input and Range types).

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Checks with
    SPARK_Mode => Off  --  float comparisons
is
   use Numbers;
   --  True when V is not finite, or below 0 (Zero_Ok) or not above 0.
   function Is_Bad (V : Real_Type; Zero_Ok : Boolean) return Boolean;
   --  The Invalid_Input result for input Name.
   function Bad (Name : String; Zero_Ok : Boolean) return Estimate_Result;
   --  True when V is outside Low .. High (a NaN is outside).
   function Outside (V : Real_Type; Low, High : Long_Float) return Boolean;
   --  No_Value when Nu is not finite and above 0, else Success with Flag.
   function Finish (Nu : Real_Type; Flag : String) return Estimate_Result;
end Ricemath_Ht_Conv.Checks;
