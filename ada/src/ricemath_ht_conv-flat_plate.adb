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
          Re,
          Pr,
          0.5,
          -Top,
          5.0E5,
          Top,
          Corr));

   function Flat_Plate_Laminar_Average_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Laminar_Average_Nusselt (Re.Value, Pr.Value),
          Re,
          Pr,
          0.5,
          -Top,
          5.0E5,
          Top,
          Corr));

   function Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Laminar_Heat_Flux_Local_Nusselt (Re.Value, Pr.Value),
          Re,
          Pr,
          0.5,
          -Top,
          5.0E5,
          Top,
          Corr));

   function Flat_Plate_Turbulent_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Turbulent_Local_Nusselt (Re.Value, Pr.Value),
          Re,
          Pr,
          0.8,
          5.0E5,
          1.0E8,
          60.0,
          Corr));

   function Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Power_Law
         (Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt (Re.Value, Pr.Value),
          Re,
          Pr,
          0.8,
          5.0E5,
          1.0E8,
          60.0,
          Corr));

   --  Gradient of (1-r^p)^q: -p q r^(p-1) f/(1-r^p).
   function Unheated
     (Plain : Scalar_Result; R : U.Measured; P, Q : Long_Float)
      return U.Result;
   function Unheated
     (Plain : Scalar_Result; R : U.Measured; P, Q : Long_Float) return U.Result
   is
   begin
      case Plain.Kind is
         when Success       =>
            declare
               F  : constant Real := Plain.Value;
               Rp : constant Real := Ops.Powf (R.Value, C (P));
               G  : constant Real :=
                 (if R.Value = Zero
                  then Zero
                  else -(C (P * Q) * Rp / R.Value) * F / (One - Rp));
            begin
               return
                 U.Combine
                   (F,
                    "xi_over_x",
                    [R.Value],
                    [R.Std_Dev],
                    [-C (Long_Float'Last)],
                    [One],
                    [G],
                    U.No_Correlation);
            end;

         when Invalid_Input =>
            return
              U.Fail
                ((Invalid_Input,
                  Plain.Name_Length,
                  Plain.Reason_Length,
                  Plain.Fault));

         when others        =>
            return
              U.Fail
                ((No_Value,
                  Plain.Name_Length,
                  Plain.Reason_Length,
                  Plain.Fault));
      end case;
   end Unheated;

   function Unheated_Start_Laminar_Factor
     (Xi_Over_X : U.Measured) return U.Result
   is (Unheated
         (Unheated_Start_Laminar_Factor (Xi_Over_X.Value),
          Xi_Over_X,
          0.75,
          -1.0 / 3.0));
   function Unheated_Start_Turbulent_Factor
     (Xi_Over_X : U.Measured) return U.Result
   is (Unheated
         (Unheated_Start_Turbulent_Factor (Xi_Over_X.Value),
          Xi_Over_X,
          0.9,
          -1.0 / 9.0));

   function Flat_Plate_Mixed_Average_Nusselt
     (Re, Pr, Re_C : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Result :=
        Flat_Plate_Mixed_Average_Nusselt (Re.Value, Pr.Value, Re_C.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R  : constant Real := Re.Value;
         P  : constant Real := Pr.Value;
         Rc : constant Real := Re_C.Value;
         Nu : constant Real := Plain.Value.Value;
         Q  : constant Real := Ops.Powf (P, C (1.0 / 3.0));
      begin
         return
           U.Combine
             (Nu,
              "re,pr,re_c",
              [R, P, Rc],
              [Re.Std_Dev, Pr.Std_Dev, Re_C.Std_Dev],
              [-C (Top), C (0.6), C (1.0E5)],
              [C (1.0E8), C (60.0), C (3.0E6)],
              [C (0.0296) * Ops.Powf (R, -C (0.2)) * Q,
               Nu / (C (3.0) * P),
               (C (0.332)
                / Ops.Sqrt (Rc)
                - C (0.0296) * Ops.Powf (Rc, -C (0.2)))
               * Q],
              Corr);
      end;
   end Flat_Plate_Mixed_Average_Nusselt;

   --  Churchill-Ozoe: the Pr slope is Nu (A - Sign w2 / (6 (1 + w2))) / Pr,
   --  with A the Pr power of the numerator and w2 the squared ratio.
   function Ozoe
     (Plain  : Result;
      Re, Pr : U.Measured;
      Corr   : U.Correlation;
      A      : Long_Float;
      W2     : Real;
      Sign   : Long_Float) return U.Result;
   function Ozoe
     (Plain  : Result;
      Re, Pr : U.Measured;
      Corr   : U.Correlation;
      A      : Long_Float;
      W2     : Real;
      Sign   : Long_Float) return U.Result is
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
              [-C (Top), -C (Top)],
              [C (5.0E5), C (Top)],
              [C (0.5) * Nu / Re.Value,
               Nu
               * (C (A) + C (Sign) * W2 / (C (6.0) * (One + W2)))
               / Pr.Value],
              Corr);
      end;
   end Ozoe;

   function Churchill_Ozoe_Flat_Plate_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Ozoe
         (Churchill_Ozoe_Flat_Plate_Local_Nusselt (Re.Value, Pr.Value),
          Re,
          Pr,
          Corr,
          1.0 / 3.0,
          Ops.Powf (C (0.0468) / Pr.Value, C (2.0 / 3.0)),
          1.0));

   function Churchill_Ozoe_Heat_Flux_Local_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Ozoe
         (Churchill_Ozoe_Heat_Flux_Local_Nusselt (Re.Value, Pr.Value),
          Re,
          Pr,
          Corr,
          0.5,
          Ops.Powf (Pr.Value / C (0.0207), C (2.0 / 3.0)),
          -1.0));
end Ricemath_Ht_Conv.Flat_Plate;
