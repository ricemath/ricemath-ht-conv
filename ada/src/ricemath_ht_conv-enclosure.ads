with Ricemath_Ht_Conv.Correlation;
with Ricemath_Ht_Conv.Uncertain;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Enclosure with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   subtype Real is Real_Type;
   subtype Result is Estimate_Result;
   package Engine is new Correlation (Numbers);
   use Engine;
   --  Dimensionless groups: Nu=h L/k, Ra on gap L, H_Over_L=height/gap.
   --  Invalid_Input checks finite Ra>=0, Pr>0, H_Over_L>0 in order.
   --  No_Value: nonfinite or nonpositive Nu. Flags follow argument order.
   --  1 + 1.44 [1-1708/Ra]+ + [(Ra/5830)^(1/3)-1]+; Ra <= 1e5.
   function Hollands_Horizontal_Enclosure_Nusselt (Ra : Real) return Result
   is (Evaluate (Ho, Ra, One, One));
   --  0.069 Ra^(1/3) Pr^0.074; Ra in [3e5,7e9].
   function Globe_Dropkin_Horizontal_Enclosure_Nusselt
     (Ra, Pr : Real) return Result
   is (Evaluate (Gd, Ra, Pr, One));
   --  g=Pr/(0.2+Pr) Ra; 0.18 g^0.29 for H/L<2,
   --  else 0.22 g^0.28/(H/L)^0.25. g>=1e3, Ra<=1e10,
   --  Pr in [1e-3,1e5], H/L in [1,10].
   function Catton_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : Real) return Result
   is (Evaluate (Ca, Ra, Pr, H_Over_L));
   --  0.42 Ra^0.25 Pr^0.012/(H/L)^0.3; Ra in [1e4,1e7],
   --  Pr in [1,2e4], H/L in [10,40].
   function Macgregor_Emery_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : Real) return Result
   is (Evaluate (Me, Ra, Pr, H_Over_L));

   --  Overloads for numbers with an uncertainty (see Uncertain). Both laws
   --  are products of powers, so the slope of an input is Nu times its
   --  exponent over the input. Hollands has kinks at Ra=1708 and Ra=5830, and
   --  Catton switches at H_Over_L=2. Within 2 standard deviations of a seam
   --  the Std_Dev is the larger of the two forms, plus the step across the
   --  seam, and the Note is "near_limit: ra" or "near_limit: h_over_l". A
   --  step of more than 1 % of the Std_Dev gives No_Value.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Hollands_Horizontal_Enclosure_Nusselt
     (Ra : U.Measured) return U.Result;
   function Catton_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Globe_Dropkin_Horizontal_Enclosure_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Macgregor_Emery_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Enclosure;
