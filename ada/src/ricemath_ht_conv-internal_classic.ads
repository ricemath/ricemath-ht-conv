--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Internal_Classic with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  All inputs are dimensionless. Invalid_Input: first nonfinite input
   --  (Re, Pr, mu ratio, Fd >0; Pe >=0). No_Value: Nu not finite or <=0.
   --  Nu=0.027 Re^0.8 Pr^(1/3) (mu/mu_w)^0.14; flags: Re>=1e4,
   --  Pr in [0.7,16700].
   function Sieder_Tate_Turbulent_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result;
   --  Nu=0.023 Re^0.8 Pr^(1/3); flags: Re>=1e4, Pr in [0.7,160].
   function Colburn_Nusselt (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu=(f/8) Re Pr/(1.07+12.7 sqrt(f/8)(Pr^(2/3)-1)); NaN (No_Value)
   --  when the denominator is not above 0. Flags: Re in [1e4,5e6],
   --  Pr in [0.5,2000].
   function Petukhov_Nusselt (Re, Pr, Fd : Real_Type) return Estimate_Result;
   --  Nu=5+0.025 Pe^0.8; flag "pe" outside [100,1e4].
   function Seban_Shimazaki_Nusselt (Pe : Real_Type) return Estimate_Result;
   --  Nu=4.82+0.0185 Pe^0.827; flag "pe" outside [100,1e4].
   function Skupinski_Nusselt (Pe : Real_Type) return Estimate_Result;
   --  Nu=7+0.025 Pe^0.8; flag "pe" outside [100,1e4].
   function Lyon_Nusselt (Pe : Real_Type) return Estimate_Result;

   --  Overloads for numbers with an uncertainty: one Measured for each input,
   --  in the order of the plain function, and an optional Correlation. The
   --  value has the bits of the plain result. The errors of the plain call
   --  stay; a negative or nonfinite Std_Dev gives Invalid_Input "std_dev". The
   --  Note names each input whose value +/- 2 Std_Dev leaves the range.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Sieder_Tate_Turbulent_Nusselt
     (Re, Pr, Viscosity_Ratio : U.Measured;
      Corr                    : U.Correlation := U.No_Correlation)
      return U.Result;
   function Colburn_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Petukhov_Nusselt
     (Re, Pr, Fd : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Seban_Shimazaki_Nusselt (Pe : U.Measured) return U.Result;
   function Skupinski_Nusselt (Pe : U.Measured) return U.Result;
   function Lyon_Nusselt (Pe : U.Measured) return U.Result;
end Ricemath_Ht_Conv.Internal_Classic;
