--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Internal_Turbulent with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Nu=0.023 Re^0.8 Pr^n, n=0.4 (To_Fluid) or 0.3 (From_Fluid), found in
   --  Long_Float and rounded once. Dimensionless. Invalid_Input: Re, Pr
   --  not finite and >0. No_Value: no finite positive Nu. Flags: Re>=1e4,
   --  Pr in [0.6,160].
   function Dittus_Boelter_Nusselt
     (Re, Pr : Real_Type; Flow : Heat_Flow) return Estimate_Result;
   --  Nu=(f/8)(Re-1000)Pr/(1+12.7 sqrt(f/8)(Pr^(2/3)-1)). Invalid_Input:
   --  Re, Pr, Fd. No_Value: numerator or denominator not above 0. Flags:
   --  Re in [3000,5e6], Pr in [0.5,2000].
   function Gnielinski_Nusselt (Re, Pr, Fd : Real_Type) return Estimate_Result;
   --  Darcy fd=1/(0.790 ln Re-1.64)^2. Invalid_Input: Re. No_Value when
   --  the bracket is not above 0. Flag "re" outside [3000,5e6].
   function Petukhov_Friction_Factor (Re : Real_Type) return Estimate_Result;
   --  Haaland Darcy factor, Rr=epsilon/D. Invalid_Input: Re >0, Rr >=0.
   --  Flags: Re in [4000,1e8], Rr in [0,0.05].
   function Haaland_Friction_Factor
     (Re, Rel_Roughness : Real_Type) return Estimate_Result;
   --  Swamee-Jain Darcy factor. Flags: Re in [5000,1e8], Rr in [1e-6,0.05].
   function Swamee_Jain_Friction_Factor
     (Re, Rel_Roughness : Real_Type) return Estimate_Result;
   --  Colebrook Darcy factor by Newton steps from the Haaland value, at
   --  most 50. No_Value when it does not converge. Flags as Haaland.
   function Colebrook_Friction_Factor
     (Re, Rel_Roughness : Real_Type) return Estimate_Result;
   --  Overloads for numbers with an uncertainty: one Measured for each real
   --  input, in the order of the plain function, and an optional Correlation.
   --  The value has the bits of the plain result. The errors of the plain call
   --  stay; a negative or nonfinite Std_Dev gives Invalid_Input "std_dev". The
   --  Note names each input whose value +/- 2 Std_Dev leaves the range.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Dittus_Boelter_Nusselt
     (Re, Pr : U.Measured;
      Flow   : Heat_Flow;
      Corr   : U.Correlation := U.No_Correlation) return U.Result;
   function Gnielinski_Nusselt
     (Re, Pr, Fd : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Petukhov_Friction_Factor (Re : U.Measured) return U.Result;
   function Haaland_Friction_Factor
     (Re, Rel_Roughness : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Swamee_Jain_Friction_Factor
     (Re, Rel_Roughness : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   --  The slope is the implicit derivative of the Colebrook equation.
   function Colebrook_Friction_Factor
     (Re, Rel_Roughness : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Internal_Turbulent;
