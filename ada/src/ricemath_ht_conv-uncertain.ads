--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.
--
--  Numbers with an uncertainty: a value and a standard deviation. A caller
--  who does not want uncertainty does not use this package; the plain
--  functions do not change. The overload of a function takes one Measured for
--  each real input, in the order of the plain function, and an optional
--  Correlation. The value has the bits of the plain result. The variance is
--  the sum over i and j of g(i) g(j) u(i) u(j) r(i, j), with g the exact
--  gradient, u the standard deviations and r the correlation (identity by
--  default).

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Uncertain with
    SPARK_Mode => Off  --  Float arithmetic.
is
   use Numbers;

   type Real_Array is array (Positive range <>) of Real_Type;

   type Measured is record
      Value   : Real_Type;
      Std_Dev : Real_Type;
   end record;

   --  A measured number (the Std_Dev is checked by the function that gets it).
   function Measure (Value, Std_Dev : Real_Type) return Measured
   is ((Value, Std_Dev));
   --  An exact number: Std_Dev is 0.
   function Exact (Value : Real_Type) return Measured
   is ((Value, Zero));

   --  Correlation matrix of the inputs, row by row (N by N, so Cells is N*N).
   --  The default (no cells) is the identity.
   subtype Correlation is Real_Array;
   No_Correlation : constant Correlation (1 .. 0) := [others => Zero];

   type Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural;
      Note_Length   : Natural;
      Count         : Natural)
   is record
      case Kind is
         when Success =>
            Value    : Real_Type;
            Std_Dev  : Real_Type;
            Gradient : Real_Array (1 .. Count);
            Note     : String (1 .. Note_Length);

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  The note of a result ("" when there is no warning), or the error text.
   function Image (Item : Result) return String;

   --  The failure result of a plain error.
   function Fail (Plain : Estimate_Result) return Result;

   --  Combine the plain value with the gradient G. Names is a comma list of
   --  the input names; Low and High are the limits of each input (an input
   --  with no limit uses -Long_Float'Last or Long_Float'Last).
   function Combine
     (Value : Real_Type;
      Names : String;
      Input : Real_Array;
      Sd    : Real_Array;
      Low   : Real_Array;
      High  : Real_Array;
      G     : Real_Array;
      Corr  : Correlation) return Result;

   --  The Invalid_Input "std_dev" result, for a Std_Dev that is negative or
   --  not finite (Has_Std_Dev_Fault).
   function Bad_Corr (N : Natural) return Result;
   function Corr_Ok (C : Correlation; N : Positive) return Boolean;
   function Combined_Spread
     (G : Real_Array; Sd : Real_Array; Corr : Correlation) return Result;
   function Name_At (Names : String; K : Positive) return String;
   function Std_Dev_Fault (Sd : Real_Array) return Result;
   function Has_Std_Dev_Fault (Sd : Real_Array) return Boolean;

   --  Of two forms of one function, the one with the larger Std_Dev (a
   --  failure wins).
   function Larger (A, B : Result) return Result;
   --  The form Best, with the step across a seam added to its Std_Dev (the
   --  Gradient grows by the same factor) and the Note "near_limit: Seam".
   --  A Step of more than 1 % of the Std_Dev gives No_Value.
   function Across_Seam
     (Best : Result; Step : Real_Type; Seam : String) return Result;
end Ricemath_Ht_Conv.Uncertain;
