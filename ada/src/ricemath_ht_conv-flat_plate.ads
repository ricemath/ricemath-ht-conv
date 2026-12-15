--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Flat_Plate with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  All groups are dimensionless; local Re and Nu=h x/k use distance x.
   --  Mean Re and Nu=h L/k use plate length L.
   --  Each Nusselt function checks finite positive inputs in argument order
   --  where present. Invalid_Input names the first invalid input.
   --  No_Value means nonfinite or nonpositive output. A range flag names
   --  the first range failure in the order stated for each function.
   --  Nu_x=0.332 sqrt(Re) cbrt(Pr); Re<=5e5, Pr>=0.6.
   function Flat_Plate_Laminar_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu_L=0.664 sqrt(Re) cbrt(Pr); Re<=5e5, Pr>=0.6.
   function Flat_Plate_Laminar_Average_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu_x=0.0296 Re^0.8 cbrt(Pr); Re in [5e5,1e8], Pr in [0.6,60].
   function Flat_Plate_Turbulent_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu_L=(0.037 (Re^0.8-Re_c^0.8)+0.664 sqrt(Re_c)) cbrt(Pr).
   --  Uses log1p and expm1 near transition. Re>=Re_c, Re<=1e8,
   --  Pr in [0.6,60], Re_c in [1e5,3e6].
   function Flat_Plate_Mixed_Average_Nusselt
     (Re, Pr, Re_C : Real_Type) return Estimate_Result;
   --  Nu_x=0.3387 sqrt(Re) cbrt(Pr)/(1+(0.0468/Pr)^(2/3))^0.25.
   --  Re<=5e5, Re Pr>=100 (pe flag).
   function Churchill_Ozoe_Flat_Plate_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu_x=0.453 sqrt(Re) cbrt(Pr); Re<5e5, Pr>=0.6.
   --  The re flag takes priority over pr at Re>=5e5.
   function Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu_x=0.0308 Re^0.8 cbrt(Pr); Re in [5e5,1e8], Pr in [0.6,60].
   function Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu_x=0.886 sqrt(Re Pr)/(1+(Pr/0.0207)^(2/3))^0.25.
   --  Re<=5e5, Re Pr>=100 (pe flag).
   function Churchill_Ozoe_Heat_Flux_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Dimensionless factor (1-r^0.75)^(-1.0 / 3.0), r=xi/x.
   --  Invalid_Input: nonfinite r, r<0, or r>=1; checked in that order.
   --  No_Value: nonpositive or nonfinite factor.
   function Unheated_Start_Laminar_Factor
     (Xi_Over_X : Real_Type) return Scalar_Result;
   --  Dimensionless factor (1-r^0.9)^(-1.0 / 9.0), r=xi/x.
   --  Invalid_Input: nonfinite r, r<0, or r>=1; checked in that order.
   --  No_Value: nonpositive or nonfinite factor.
   function Unheated_Start_Turbulent_Factor
     (Xi_Over_X : Real_Type) return Scalar_Result;
end Ricemath_Ht_Conv.Flat_Plate;
