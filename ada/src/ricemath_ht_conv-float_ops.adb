with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Ht_Conv.Float_Ops is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function To_Long is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Inf : constant Real := Real (To_Long (16#7FF0_0000_0000_0000#));
   Nan : constant Real := Real (To_Long (16#7FF8_0000_0000_0000#));

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));

   function Is_Nan (V : Real) return Boolean
   is (V /= V);

   function Is_Finite (V : Real) return Boolean
   is (V = V and then V >= -Real'Last and then V <= Real'Last);

   function Abs_Of (V : Real) return Real
   is (abs V);

   function Sqrt (V : Real) return Real is
   begin
      if Is_Nan (V) or else V < 0.0 then
         return Nan;
      elsif V > Real'Last then
         return Inf;
      end if;
      return Fn.Sqrt (V);
   end Sqrt;

   function Exp (V : Real) return Real is
   begin
      if Is_Nan (V) then
         return V;
      elsif V > Real (Long_Float'(710.0)) then
         return Inf;
      elsif V < Real (Long_Float'(-746.0)) then
         return 0.0;
      end if;
      return Fn.Exp (V);
   exception
      when Constraint_Error =>
         return (if V > 0.0 then Inf else 0.0);
   end Exp;

   function Ln (V : Real) return Real is
   begin
      if Is_Nan (V) or else V < 0.0 then
         return Nan;
      elsif V = 0.0 then
         return -Inf;
      elsif V > Real'Last then
         return Inf;
      end if;
      return Fn.Log (V);
   end Ln;

   function Exp_M1 (V : Real) return Real is
      U : constant Real := Exp (V);
   begin
      if Is_Nan (V) or else U > Real'Last then
         return U;
      elsif U = 1.0 then
         return V;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      end if;
      return (U - 1.0) * V / Ln (U);
   end Exp_M1;

   function Ln_1P (V : Real) return Real is
      U : constant Real := 1.0 + V;
   begin
      if Is_Nan (V) or else V < -1.0 then
         return Nan;
      elsif U = 1.0 or else U > Real'Last then
         return (if U = 1.0 then V else Inf);
      end if;
      return Ln (U) * V / (U - 1.0);
   end Ln_1P;

   function Is_Odd_Integer (V : Real) return Boolean;
   function Is_Odd_Integer (V : Real) return Boolean is
      Half : constant Real := Real'Floor (V / 2.0);
   begin
      return Real'Floor (V) = V and then Half * 2.0 /= V;
   end Is_Odd_Integer;

   function Powf (V, P : Real) return Real is
      Mag  : Real;
      Flip : constant Boolean := V < 0.0 and then Is_Odd_Integer (P);
      Base : constant Real := Abs_Of (V);
   begin
      if P = 0.0 or else V = 1.0 then
         return 1.0;
      elsif Is_Nan (V) or else Is_Nan (P) then
         return Nan;
      elsif V < 0.0 and then Real'Floor (P) /= P and then Is_Finite (P) then
         return Nan;
      elsif Base = 0.0 or else Base > Real'Last or else not Is_Finite (P) then
         --  Zero, infinite base or infinite exponent: a limit value.
         Mag :=
           (if (Base < 1.0) = (P > 0.0) and then Base /= 1.0
            then 0.0
            elsif Base = 1.0
            then 1.0
            else Inf);
      else
         Mag := Fn."**" (Base, P);
      end if;
      return (if Flip then -Mag else Mag);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return (if Flip then -Inf else Inf);
   end Powf;

   function Cbrt (V : Real) return Real is
      R : Real;
   begin
      if Is_Nan (V) or else V = 0.0 or else not Is_Finite (V) then
         return V;
      end if;
      R := Powf (Abs_Of (V), 1.0 / 3.0);
      --  Divide before correction so a finite input cannot overflow R cubed.
      R := R - (R - (Abs_Of (V) / R) / R) / 3.0;
      return (if V < 0.0 then -R else R);
   end Cbrt;
end Ricemath_Ht_Conv.Float_Ops;
