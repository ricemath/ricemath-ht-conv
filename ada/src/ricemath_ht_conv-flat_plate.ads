with Ricemath_Ht_Conv.Correlation;
with Ricemath_Ht_Conv.Uncertain;
--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Flat_Plate with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   subtype Real is Real_Type;
   subtype Result is Estimate_Result;
   package Engine is new Correlation (Numbers);
   use Engine;
   --  Dimensionless groups: local Nu=h x/k, mean Nu=h L/k.
   --  Invalid_Input checks finite positive arguments in argument order.
   --  No_Value: nonfinite or nonpositive Nu. Flags follow the stated order.
   --  Nu_x=0.332 sqrt(Re) cbrt(Pr); Re<=5e5, Pr>=0.6.
   function Flat_Plate_Laminar_Local_Nusselt (Re, Pr : Real) return Result
   is (Evaluate (Ll, Re, Pr, One));
   --  Nu_L=0.664 sqrt(Re) cbrt(Pr); Re<=5e5, Pr>=0.6.
   function Flat_Plate_Laminar_Average_Nusselt (Re, Pr : Real) return Result
   is (Evaluate (La, Re, Pr, One));
   --  Nu_x=0.0296 Re^0.8 cbrt(Pr); Re in [5e5,1e8], Pr in [0.6,60].
   function Flat_Plate_Turbulent_Local_Nusselt (Re, Pr : Real) return Result
   is (Evaluate (Tl, Re, Pr, One));
   --  Nu_L=(0.037 (Re^0.8-Re_c^0.8)+0.664 sqrt(Re_c)) cbrt(Pr).
   --  Uses log1p and expm1 near transition. Re>=Re_c, Re<=1e8,
   --  Pr in [0.6,60], Re_c in [1e5,3e6].
   function Flat_Plate_Mixed_Average_Nusselt
     (Re, Pr, Re_C : Real) return Result
   is (Evaluate (Mix, Re, Pr, Re_C));
   --  Nu_x=0.3387 sqrt(Re) cbrt(Pr)/(1+(0.0468/Pr)^(2/3))^0.25.
   --  Re<=5e5, Re Pr>=100 (pe flag).
   function Churchill_Ozoe_Flat_Plate_Local_Nusselt
     (Re, Pr : Real) return Result
   is (Evaluate (Co, Re, Pr, One));
   --  Nu_x=0.453 sqrt(Re) cbrt(Pr); Re<5e5, Pr>=0.6.
   function Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
     (Re, Pr : Real) return Result
   is (Evaluate (Lq, Re, Pr, One));
   --  Nu_x=0.0308 Re^0.8 cbrt(Pr); Re in [5e5,1e8], Pr in [0.6,60].
   function Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
     (Re, Pr : Real) return Result
   is (Evaluate (Tq, Re, Pr, One));
   --  Nu_x=0.886 sqrt(Re Pr)/(1+(Pr/0.0207)^(2/3))^0.25.
   --  Re<=5e5, Re Pr>=100 (pe flag).
   function Churchill_Ozoe_Heat_Flux_Local_Nusselt
     (Re, Pr : Real) return Result
   is (Evaluate (Cq, Re, Pr, One));
   --  Dimensionless factor (1-r^0.75)^(-1.0 / 3.0), r=xi/x.
   --  Invalid_Input: nonfinite r, r<0, r>=1. No_Value: invalid output.
   function Unheated_Start_Laminar_Factor
     (Xi_Over_X : Real) return Scalar_Result
   is (Factor (Xi_Over_X, 0.75, -1.0 / 3.0));
   --  Dimensionless factor (1-r^0.9)^(-1.0 / 9.0), r=xi/x.
   --  Invalid_Input: nonfinite r, r<0, r>=1. No_Value: invalid output.
   function Unheated_Start_Turbulent_Factor
     (Xi_Over_X : Real) return Scalar_Result
   is (Factor (Xi_Over_X, 0.9, -1.0 / 9.0));

   --  Overloads for numbers with an uncertainty (see Uncertain): one Measured
   --  for each input and an optional Correlation. The value has the bits of
   --  the plain result; the plain errors stay. The gradient is the closed form
   --  of the power law (a Re^p Pr^(1/3)).
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Flat_Plate_Laminar_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Flat_Plate_Laminar_Average_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Flat_Plate_Turbulent_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  The factor (1-r^p)^q with r in [0,1): near_limit: xi_over_x when
   --  r + 2 Std_Dev reaches 1.
   function Unheated_Start_Laminar_Factor
     (Xi_Over_X : U.Measured) return U.Result;
   function Unheated_Start_Turbulent_Factor
     (Xi_Over_X : U.Measured) return U.Result;
   --  Mixed average: Nu=(0.037 (Re^0.8-Re_c^0.8)+0.664 Re_c^0.5) Pr^(1/3).
   function Flat_Plate_Mixed_Average_Nusselt
     (Re, Pr, Re_C : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  Churchill-Ozoe: Nu = K Re^0.5 Pr^p / (1+w^2)^(1/4).
   function Churchill_Ozoe_Flat_Plate_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Ozoe_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Flat_Plate;
