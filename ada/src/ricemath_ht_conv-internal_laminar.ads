--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Internal_Laminar with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Dimensionless inputs. Invalid_Input: first bad input in argument
   --  order (Re, Pr, mu ratio >0; D/L >=0). No_Value: Nu not finite or <=0.
   --  Gz=(D/L) Re Pr; Nu=3.66+0.0668 Gz/(1+0.04 Gz^(2/3)); flag Re>2300.
   function Hausen_Nusselt
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result;
   --  Nu=1.86 Gz^(1/3) mu_ratio^0.14; No_Value at D/L=0. Flags: re>2300,
   --  pr outside [0.48,16700], ratio outside [0.0044,9.75], g<2 (gz).
   function Sieder_Tate_Laminar_Nusselt
     (Re, Pr, D_Over_L, Viscosity_Ratio : Real_Type) return Estimate_Result;
   --  VDI mean Nu, (3.66^3+0.7^3+a^3+b^3)^(1/3). Flags: re>2300,
   --  pr outside [0.1,1000]. Inputs and errors as Hausen.
   function Vdi_Laminar_Mean_Nusselt_T
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result;
   --  Shah mean Nu, three pieces in x=1/Gz; 3.657 at D/L=0. Flag re>2300.
   function Shah_Entry_Mean_Nusselt_T
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result;
   --  Fully developed rectangular duct Nu (constant wall temperature),
   --  aspect in [0,1] (short over long side). Invalid_Input otherwise.
   function Shah_London_Rectangular_Nusselt_T
     (Aspect : Real_Type) return Estimate_Result;
   --  Same, constant axial heat flux (H1).
   function Shah_London_Rectangular_Nusselt_H1
     (Aspect : Real_Type) return Estimate_Result;
   --  D=2 w h/(w+h), in the unit of w and h (both finite, >0).
   --  No_Value when the result is not finite and positive.
   function Rectangular_Hydraulic_Diameter
     (Width, Height : Real_Type) return Scalar_Result;

   --  Overload for numbers with an uncertainty (see Uncertain): one Measured
   --  for Width and Height, and an optional Correlation. No range limit, so
   --  the Note is empty.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Rectangular_Hydraulic_Diameter
     (Width, Height : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  Hausen with Measured inputs; d_over_l is exact at 0 (gradient finite).
   function Hausen_Nusselt
     (Re, Pr, D_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  Shah entry mean Nu; near a seam (Gz 200, 1/0.03) the Gz std_dev decides.
   function Shah_Entry_Mean_Nusselt_T
     (Re, Pr, D_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  Sieder-Tate (Nu=1.86 g, so each slope is a power of its input).
   function Sieder_Tate_Laminar_Nusselt
     (Re, Pr, D_Over_L, Viscosity_Ratio : U.Measured;
      Corr                              : U.Correlation := U.No_Correlation)
      return U.Result;
   --  VDI mean Nu for a constant wall temperature.
   function Vdi_Laminar_Mean_Nusselt_T
     (Re, Pr, D_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  Shah-London polynomials in the aspect ratio (slope of the polynomial).
   function Shah_London_Rectangular_Nusselt_T
     (Aspect : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Shah_London_Rectangular_Nusselt_H1
     (Aspect : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Internal_Laminar;
