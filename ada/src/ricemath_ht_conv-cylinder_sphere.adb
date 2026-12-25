with Ricemath_Ht_Conv.Correlation;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Cylinder_Sphere is
   package Engine is new Correlation (Numbers);
   use Engine;
   package Ops is new Float_Ops (Real_Type);
   function C (V : Long_Float) return Real_Type renames Ops.From_F64;
   Top : constant Long_Float := Long_Float'Last;
   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Cb, Re, Pr, One));
   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : Real_Type) return Estimate_Result
   is (Evaluate (Z, Re, Pr, Pr_Wall));
   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Wh, Re, Pr, Viscosity_Ratio));
   function Fand_Cylinder_Nusselt (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Fa, Re, Pr, One));
   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Pl, Re, Pr, Viscosity_Ratio));
   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Sg, Re, Pr, One));

   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : U.Measured;
      Corr                    : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Whitaker_Sphere_Nusselt (Re.Value, Pr.Value, Viscosity_Ratio.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R     : constant Real_Type := Re.Value;
         P     : constant Real_Type := Pr.Value;
         V     : constant Real_Type := Viscosity_Ratio.Value;
         Pp    : constant Real_Type := Ops.Powf (P, C (0.4));
         Vq    : constant Real_Type := Ops.Sqrt (Ops.Sqrt (V));
         Inner : constant Real_Type :=
           C (0.4) * Ops.Sqrt (R) + C (0.06) * Ops.Powf (R, C (2.0 / 3.0));
         D_Re  : constant Real_Type :=
           (C (0.2) / Ops.Sqrt (R)
            + C (0.04) * Ops.Powf (R, C (-1.0 / 3.0)))
           * Pp * Vq;
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr,viscosity_ratio",
              [R, P, V],
              [Re.Std_Dev, Pr.Std_Dev, Viscosity_Ratio.Std_Dev],
              [C (3.5), C (0.71), One],
              [C (7.6E4), C (380.0), C (3.2)],
              [D_Re,
               Inner * C (0.4) * Pp / P * Vq,
               Inner * Pp * Vq / (C (4.0) * V)],
              Corr);
      end;
   end Whitaker_Sphere_Nusselt;

   function Fand_Cylinder_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Fand_Cylinder_Nusselt (Re.Value, Pr.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R    : constant Real_Type := Re.Value;
         P    : constant Real_Type := Pr.Value;
         Pp   : constant Real_Type := Ops.Powf (P, C (0.3));
         Sum  : constant Real_Type :=
           C (0.35)
           + C (0.34) * Ops.Sqrt (R)
           + C (0.15) * Ops.Powf (R, C (0.58));
         D_Re : constant Real_Type :=
           (C (0.17) / Ops.Sqrt (R) + C (0.087) * Ops.Powf (R, C (-0.42)))
           * Pp;
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr",
              [R, P],
              [Re.Std_Dev, Pr.Std_Dev],
              [C (0.1), -C (Top)],
              [C (1.0E5), C (Top)],
              [D_Re, Sum * C (0.3) * Pp / P],
              Corr);
      end;
   end Fand_Cylinder_Nusselt;

   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : U.Measured;
      Corr                    : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Perkins_Leppert_Cylinder_Nusselt
          (Re.Value, Pr.Value, Viscosity_Ratio.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R    : constant Real_Type := Re.Value;
         P    : constant Real_Type := Pr.Value;
         V    : constant Real_Type := Viscosity_Ratio.Value;
         Pp   : constant Real_Type := Ops.Powf (P, C (0.4));
         Vq   : constant Real_Type := Ops.Sqrt (Ops.Sqrt (V));
         Sum  : constant Real_Type :=
           C (0.31) * Ops.Sqrt (R) + C (0.11) * Ops.Powf (R, C (0.67));
         D_Re : constant Real_Type :=
           (C (0.155) / Ops.Sqrt (R) + C (0.0737) * Ops.Powf (R, C (-0.33)))
           * Pp * Vq;
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr,viscosity_ratio",
              [R, P, V],
              [Re.Std_Dev, Pr.Std_Dev, Viscosity_Ratio.Std_Dev],
              [C (2.0E3), One, -C (Top)],
              [C (1.2E5), C (7.0), C (Top)],
              [D_Re,
               Sum * C (0.4) * Pp / P * Vq,
               Sum * Pp * Vq / (C (4.0) * V)],
              Corr);
      end;
   end Perkins_Leppert_Cylinder_Nusselt;
end Ricemath_Ht_Conv.Cylinder_Sphere;
