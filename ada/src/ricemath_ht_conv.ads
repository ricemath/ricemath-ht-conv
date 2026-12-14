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
end Ricemath_Ht_Conv;
