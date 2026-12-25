--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Phase_Change with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Saturated liquid and vapour, SI units. Liquid_Density must exceed
   --  Vapour_Density.
   type Saturation is record
      Liquid_Density       : Real_Type;  --  kg/m3
      Vapour_Density       : Real_Type;  --  kg/m3
      Liquid_Viscosity     : Real_Type;  --  Pa s
      Liquid_Conductivity  : Real_Type;  --  W/(m K)
      Liquid_Heat_Capacity : Real_Type; --  J/(kg K)
      Latent_Heat          : Real_Type;  --  J/kg
      Surface_Tension      : Real_Type;  --  N/m
   end record;

   --  Rohsenow nucleate boiling heat flux in W/m2; the error can be 100
   --  percent. Invalid_Input names the first bad input in argument order.
   function Rohsenow_Heat_Flux
     (Fluid : Saturation; G, Csf, N, Delta_T : Real_Type)
      return Estimate_Result;
   --  Excess temperature in K for a heat flux in W/m2.
   function Rohsenow_Excess_Temperature
     (Fluid : Saturation; G, Csf, N, Heat_Flux : Real_Type)
      return Estimate_Result;
   --  pi/24, the constant of a large flat plate.
   function Zuber_Large_Plate_Constant return Real_Type;
   --  Zuber critical heat flux in W/m2 (Plate_Constant is 0.1309
   --  for a large plate).
   function Zuber_Critical_Heat_Flux
     (Fluid : Saturation; G, Plate_Constant : Real_Type)
      return Estimate_Result;
   --  G cos(Angle) in m/s2; Angle in rad from the vertical, below pi/2.
   function Inclined_Plate_Gravity
     (G, Angle : Real_Type) return Estimate_Result;
   --  Nusselt film thickness in m at distance X in m from the top.
   function Nusselt_Film_Thickness
     (Fluid : Saturation; G, X, Delta_T : Real_Type) return Estimate_Result;
   --  Local coefficient in W/(m2 K) at distance X.
   function Nusselt_Film_Local_Coefficient
     (Fluid : Saturation; G, X, Delta_T : Real_Type) return Estimate_Result;
   --  Mean coefficient in W/(m2 K) of a plate of height Length. The flag
   --  "film_reynolds_number" is set above a film Reynolds number of 30.
   function Nusselt_Film_Condensation_Plate
     (Fluid : Saturation; G, Length, Delta_T : Real_Type)
      return Estimate_Result;
   --  Condensate flow in kg/(m s) per metre of width.
   function Condensate_Flow_Per_Width
     (Mean_Coefficient, Delta_T, Length, Latent_Heat : Real_Type)
      return Estimate_Result;
   --  4 Flow / Liquid_Viscosity; the flag "film_reynolds_number" above 30.
   function Film_Reynolds_Number
     (Flow, Liquid_Viscosity : Real_Type) return Estimate_Result;
end Ricemath_Ht_Conv.Phase_Change;
