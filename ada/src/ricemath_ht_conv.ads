with Ada.Unchecked_Conversion;
with Interfaces;

--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

package Ricemath_Ht_Conv
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Status_Kind is (Success, Invalid_Input, No_Value, Out_Of_Range);
   type Error
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;

   function Invalid (Name, Reason : String) return Error;
   function No_Result (Reason : String) return Error;
   function Outside_Range (Name : String) return Error;
   function Display (Fault : Error) return String
   with
     Pre =>
       Fault.Reason_Length <= Natural'Last - 64
       and then Fault.Name_Length <= Natural'Last - Fault.Reason_Length - 64;

   type Heat_Flow is (To_Fluid, From_Fluid);
   type Tube_Layout is (Aligned, Staggered);
   type Batch_Error is record
      Expected : Natural;
      Found    : Natural;
   end record;

   --  Float constants and comparisons use IEEE arithmetic outside SPARK.
   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      subtype Real_Type is Real;
      Zero            : constant Real := Real (Long_Float'(0.0));
      One             : constant Real := Real (Long_Float'(1.0));
      Two             : constant Real := Real (Long_Float'(2.0));
      Half            : constant Real := Real (Long_Float'(0.5));
      Epsilon         : constant Real := Real'Model_Epsilon;
      Max             : constant Real := Real'Last;
      Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
      Mantissa_Digits : constant Positive := Real'Machine_Mantissa;
      --  IEEE quiet NaN, narrowed from the Rust f64 representation.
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

      function In_Range (Item : Estimate) return Boolean
      is (Item.Name_Length = 0);
      function Checked (Item : Estimate) return Scalar_Result
      is (if In_Range (Item)
          then (Success, 0, 0, Item.Value)
          else
            (Out_Of_Range,
             Item.Name_Length,
             0,
             Outside_Range (Item.Out_Of_Range)));
   private
      function To_Long is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      Nan : constant Real := Real (To_Long (16#7FF8_0000_0000_0000#));
   end Numerics;

   package Single is new Numerics (Float)with SPARK_Mode => Off;
   package Double is new Numerics (Long_Float)with SPARK_Mode => Off;
end Ricemath_Ht_Conv;
