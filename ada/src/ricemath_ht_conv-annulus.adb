with Ricemath_Ht_Conv.Correlation;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Annulus is
   package Engine is new Correlation (Numbers);
   use Engine;
   package Ops is new Float_Ops (Real_Type);
   function C (V : Long_Float) return Real_Type renames Ops.From_F64;
   Top : constant Long_Float := Long_Float'Last;
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Ac, Ra, Pr, Diameter_Ratio));
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Asph, Ra, Pr, Diameter_Ratio));

   --  d ln(Nu)/d ln(Pr) part: 0.25 * 0.861 / (pr + 0.861) per unit of 1/pr.
   function Pr_Slope (Pr : Real_Type) return Real_Type
   is (C (0.25) * C (0.861) / (Pr * (Pr + C (0.861))));

   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : U.Measured;
      Corr                   : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Concentric_Cylinders_Conductivity_Ratio
          (Ra.Value, Pr.Value, Diameter_Ratio.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         A  : constant Real_Type := Ra.Value;
         P  : constant Real_Type := Pr.Value;
         R  : constant Real_Type := Diameter_Ratio.Value;
         Nu : constant Real_Type := Plain.Value.Value;
         X  : constant Real_Type := (R - One) * C (0.5);
         S  : constant Real_Type := One + Ops.Powf (R, -C (0.6));
         Dr : constant Real_Type :=
           One
           / (R * Ops.Ln (R))
           - C (0.375) / X
           + C (0.75) * Ops.Powf (R, -C (1.6)) / S;
      begin
         return
           U.Combine
             (Nu,
              "ra,pr,diameter_ratio",
              [A, P, R],
              [Ra.Std_Dev, Pr.Std_Dev, Diameter_Ratio.Std_Dev],
              [-C (Top), -C (Top), -C (Top)],
              [C (Top), C (Top), C (Top)],
              [Nu * C (0.25) / A, Nu * Pr_Slope (P), Nu * Dr],
              Corr);
      end;
   end Concentric_Cylinders_Conductivity_Ratio;

   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : U.Measured;
      Corr                   : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Concentric_Spheres_Conductivity_Ratio
          (Ra.Value, Pr.Value, Diameter_Ratio.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         A  : constant Real_Type := Ra.Value;
         P  : constant Real_Type := Pr.Value;
         R  : constant Real_Type := Diameter_Ratio.Value;
         Nu : constant Real_Type := Plain.Value.Value;
         X  : constant Real_Type := (R - One) * C (0.5);
         S  : constant Real_Type := One + Ops.Powf (R, -C (1.4));
         Dr : constant Real_Type :=
           C (0.125) / X - One / R + C (1.75) * Ops.Powf (R, -C (2.4)) / S;
      begin
         return
           U.Combine
             (Nu,
              "ra,pr,diameter_ratio",
              [A, P, R],
              [Ra.Std_Dev, Pr.Std_Dev, Diameter_Ratio.Std_Dev],
              [-C (Top), -C (Top), -C (Top)],
              [C (Top), C (Top), C (Top)],
              [Nu * C (0.25) / A, Nu * Pr_Slope (P), Nu * Dr],
              Corr);
      end;
   end Concentric_Spheres_Conductivity_Ratio;
end Ricemath_Ht_Conv.Annulus;
