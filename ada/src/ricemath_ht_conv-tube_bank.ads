--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Tube_Bank with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Mean Nusselt number of a bank of 20 rows or more, Zukauskas:
   --  Nu=C Re^m Pr^0.36 (Pr/Pr_Wall)^(1/4). All inputs dimensionless; Re uses
   --  the tube diameter and the largest bank velocity. Invalid_Input: Re, Pr,
   --  Pr_Wall, St_Over_Sl not finite and >0. No_Value: no finite Nu above 0.
   --  Flags: Re in [10,2e6], Pr in [0.7,500], Aligned St_Over_Sl >=0.7.
   function Zukauskas_Tube_Bank_Nusselt
     (Layout : Tube_Layout; Re, Pr, Pr_Wall, St_Over_Sl : Real_Type)
      return Estimate_Result;

   --  Factor for fewer than 20 rows, linear in the row table; 1 from 20
   --  rows. Dimensionless. Invalid_Input: Rows >=1 (name "rows").
   function Zukauskas_Row_Correction
     (Layout : Tube_Layout; Rows : Natural) return Estimate_Result;

   --  Pairs of row count and factor for Row_Factor.
   type Row_Pair is record
      Rows   : Natural;
      Factor : Long_Float;
   end record;
   type Row_Table is array (Positive range <>) of Row_Pair;
   --  Linear interpolation over consecutive pairs; 1 from 20 rows, and 1
   --  when no interval holds Rows.
   function Row_Factor (Rows : Natural; Table : Row_Table) return Real_Type;

   --  Vmax/V of a bank. Aligned: St/(St-1). Staggered: Sd=sqrt(Sl^2+(St/2)^2),
   --  2(Sd-1)<St-1 gives St/(2(Sd-1)), else St/(St-1). Dimensionless pitch
   --  ratios. Invalid_Input: St_Over_D finite >1, Sl_Over_D finite >0, and
   --  staggered Sd >1 (name "sl_over_d"). No_Value: no finite value above 0.
   function Tube_Bank_Max_Velocity_Ratio
     (Layout : Tube_Layout; St_Over_D, Sl_Over_D : Real_Type)
      return Estimate_Result;

   --  Overload for numbers with an uncertainty (see Uncertain): one Measured
   --  for St_Over_D and Sl_Over_D, and an optional Correlation. A staggered
   --  bank takes the smaller of two gaps; within 2 standard deviations of the
   --  seam the Std_Dev is the larger of the two forms and the Note is
   --  "near_limit: longitudinal_pitch". St_Over_D near 1 is flagged too.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   --  Zukauskas bank: seams at Re 100, 1000, 2e5 and (staggered) St_Over_Sl 2.
   function Zukauskas_Tube_Bank_Nusselt
     (Layout                      : Tube_Layout;
      Re, Pr, Pr_Wall, St_Over_Sl : U.Measured;
      Corr                        : U.Correlation := U.No_Correlation)
      return U.Result;
   function Tube_Bank_Max_Velocity_Ratio
     (Layout               : Tube_Layout;
      St_Over_D, Sl_Over_D : U.Measured;
      Corr                 : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Tube_Bank;
