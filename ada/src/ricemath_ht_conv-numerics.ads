with Ada.Unchecked_Conversion;

--  Float constants and comparisons use IEEE arithmetic outside SPARK.

generic
   type Real is digits <>;
package Ricemath_Ht_Conv.Numerics with SPARK_Mode => Off is
   subtype Real_Type is Real;
   Zero            : constant Real := Real (Long_Float'(0.0));
   One             : constant Real := Real (Long_Float'(1.0));
   Two             : constant Real := Real (Long_Float'(2.0));
   Half            : constant Real := Real (Long_Float'(0.5));
   Epsilon         : constant Real := Real'Model_Epsilon;
   Max             : constant Real := Real'Last;
   Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
   --  Deferred to the body so no floating operation constructs the NaN.
   Nan             : constant Real;

   type Estimate (Name_Length : Natural) is record
      Value        : Real;
      Out_Of_Range : String (1 .. Name_Length);
   end record;

   type Scalar_Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            Value : Real;

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   type Estimate_Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            Value : Estimate (Name_Length);

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   function In_Range (Item : Estimate) return Boolean;
   function Checked (Item : Estimate) return Scalar_Result;
private
   type Bits is mod 2**Real'Size;
   for Bits'Size use Real'Size;
   function To_Real is new Ada.Unchecked_Conversion (Bits, Real);
   Nan : constant Real :=
     To_Real (2**(Real'Size - 1) - 2**(Real'Machine_Mantissa - 2));
end Ricemath_Ht_Conv.Numerics;
