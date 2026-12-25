--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Flat_Plate is
   package Ops is new Float_Ops (Real);
   function C (V : Long_Float) return Real renames Ops.From_F64;
   Top : constant Long_Float := Long_Float'Last;

   --  Gradient of a Re^p Pr^(1/3): (p Nu / Re, Nu / (3 Pr)). Low_Re and
   --  High_Re are the Re limits; the Pr limits are 0.6 and Hi_Pr.
   function Power_Law
     (Plain  : Result;
      Re, Pr : U.Measured;
      P      : Long_Float;
      Low_Re : Long_Float;
      Hi_Re  : Long_Float;
      Hi_Pr  : Long_Float;
      Corr   : U.Correlation) return U.Result;
   function Power_Law
     (Plain  : Result;
      Re, Pr : U.Measured;
      P      : Long_Float;
      Low_Re : Long_Float;
      Hi_Re  : Long_Float;
      Hi_Pr  : Long_Float;
      Corr   : U.Correlation) return U.Result is
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Nu : constant Real := Plain.Value.Value;
      begin
         return
           U.Combine
             (Nu,
              "re,pr",
              [Re.Value, Pr.Value],
              [Re.Std_Dev, Pr.Std_Dev],
              [C (Low_Re), C (0.6)],
              [C (Hi_Re), C (Hi_Pr)],
              [C (P) * Nu / Re.Value, Nu / (C (3.0) * Pr.Value)],
              Corr);
      end;
   end Power_Law;

   function Flat_Plate_Laminar_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Laminar_Local_Nusselt (Re.Value, Pr.Value),
          Re, Pr, 0.5, -Top, 5.0E5, Top, Corr));

   function Flat_Plate_Laminar_Average_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Laminar_Average_Nusselt (Re.Value, Pr.Value),
          Re, Pr, 0.5, -Top, 5.0E5, Top, Corr));

   function Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Laminar_Heat_Flux_Local_Nusselt (Re.Value, Pr.Value),
          Re, Pr, 0.5, -Top, 5.0E5, Top, Corr));

   function Flat_Plate_Turbulent_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Turbulent_Local_Nusselt (Re.Value, Pr.Value),
          Re, Pr, 0.8, 5.0E5, 1.0E8, 60.0, Corr));

   function Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt (Re.Value, Pr.Value),
          Re, Pr, 0.8, 5.0E5, 1.0E8, 60.0, Corr));
end Ricemath_Ht_Conv.Flat_Plate;
