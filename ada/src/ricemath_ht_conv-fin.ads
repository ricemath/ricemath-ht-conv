--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Fin with
    SPARK_Mode => Off  --  Fin efficiencies use float arithmetic.
is
   use Numbers;
   --  Straight/pin: ml=m*L >= 0, tip_parameter=h_tip/(m*k) >= 0.
   --  Annular: 0 < inner_mr <= outer_mr; equal radii give 1.
   --  Corrected length: nonnegative inputs in the same length unit.
   --  Surface: eta in [0,1], 0 <= fin_area <= total_area > 0.
   --  All inputs finite; results have no range flag. Invalid_Input names
   --  the first invalid argument; No_Value rejects unrepresentable output.
   function Straight_Fin_Efficiency_Adiabatic_Tip
     (Ml : Real_Type) return Estimate_Result;
   function Straight_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : Real_Type) return Estimate_Result;
   function Pin_Fin_Efficiency_Adiabatic_Tip
     (Ml : Real_Type) return Estimate_Result;
   function Pin_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : Real_Type) return Estimate_Result;
   function Corrected_Fin_Length
     (Length, Area_Over_Perimeter : Real_Type) return Estimate_Result;
   function Overall_Surface_Efficiency
     (Fin_Efficiency, Fin_Area, Total_Area : Real_Type) return Estimate_Result;
   function Annular_Fin_Efficiency_Adiabatic_Tip
     (Inner_Mr, Outer_Mr : Real_Type) return Estimate_Result;
   function Annular_Fin_Efficiency_Convective_Tip
     (Inner_Mr, Outer_Mr, Tip_Parameter : Real_Type) return Estimate_Result;

   --  Overloads for numbers with an uncertainty (see Uncertain): one Measured
   --  for each real input, and an optional Correlation. The value has the
   --  bits of the plain result. These inputs have no range limit, so the
   --  Note is empty.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Corrected_Fin_Length
     (Length, Area_Over_Perimeter : U.Measured;
      Corr                        : U.Correlation := U.No_Correlation)
      return U.Result;
   function Overall_Surface_Efficiency
     (Fin_Efficiency, Fin_Area, Total_Area : U.Measured;
      Corr                                 : U.Correlation := U.No_Correlation)
      return U.Result;
   function Straight_Fin_Efficiency_Adiabatic_Tip
     (Ml : U.Measured) return U.Result;
   function Straight_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Pin_Fin_Efficiency_Adiabatic_Tip (Ml : U.Measured) return U.Result;
   function Pin_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  Annular fins: the slope is by derivative numbers. Near the seam of the
   --  short-gap series (within 2 standard deviations of the gap 0.01, or
   --  0.01 Outer_Mr when Outer_Mr < 1) the Std_Dev is the larger of the two
   --  forms and the Note is "near_limit: outer_mr". Equal radii have no
   --  slope: a Measured with a Std_Dev gives No_Value.
   function Annular_Fin_Efficiency_Adiabatic_Tip
     (Inner_Mr, Outer_Mr : U.Measured;
      Corr               : U.Correlation := U.No_Correlation)
      return U.Result;
   function Annular_Fin_Efficiency_Convective_Tip
     (Inner_Mr, Outer_Mr, Tip_Parameter : U.Measured;
      Corr                              : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Fin;
