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
           (C (0.2) / Ops.Sqrt (R) + C (0.04) * Ops.Powf (R, C (-1.0 / 3.0)))
           * Pp
           * Vq;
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

   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain   : constant Estimate_Result :=
        Zukauskas_Cylinder_Nusselt (Re.Value, Pr.Value, Pr_Wall.Value);
      type Seams is array (1 .. 3) of Long_Float;
      Re_Seam : constant Seams := [40.0, 1000.0, 2.0E5];

      function Side_Value
        (R, P, W : Real_Type; Re_Side, N_Side : Natural) return Real_Type;
      function Side_Value
        (R, P, W : Real_Type; Re_Side, N_Side : Natural) return Real_Type
      is
         K : constant Long_Float :=
           (case Re_Side is
              when 0      => 0.75,
              when 1      => 0.51,
              when 2      => 0.26,
              when others => 0.076);
         M : constant Long_Float :=
           (case Re_Side is
              when 0      => 0.4,
              when 1      => 0.5,
              when 2      => 0.6,
              when others => 0.7);
         N : constant Long_Float := (if N_Side = 0 then 0.37 else 0.36);
      begin
         return
           ((C (K) * Ops.Powf (R, C (M))) * Ops.Powf (P, C (N)))
           * Ops.Sqrt (Ops.Sqrt (P / W));
      end Side_Value;

      function Form (Re_Side, N_Side : Natural) return U.Result;
      function Form (Re_Side, N_Side : Natural) return U.Result is
         Nu : constant Real_Type :=
           Side_Value (Re.Value, Pr.Value, Pr_Wall.Value, Re_Side, N_Side);
         M  : constant Long_Float :=
           (case Re_Side is
              when 0      => 0.4,
              when 1      => 0.5,
              when 2      => 0.6,
              when others => 0.7);
         N  : constant Long_Float := (if N_Side = 0 then 0.37 else 0.36);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr,pr_wall",
              [Re.Value, Pr.Value, Pr_Wall.Value],
              [Re.Std_Dev, Pr.Std_Dev, Pr_Wall.Std_Dev],
              [C (1.0), C (0.7), -C (Top)],
              [C (1.0E6), C (500.0), C (Top)],
              [C (M) * Nu / Re.Value,
               (C (N) + C (0.25)) * Nu / Pr.Value,
               -C (0.25) * Nu / Pr_Wall.Value],
              Corr);
      end Form;

      Re0      : Natural := 0;
      N0       : constant Natural := (if Pr.Value > C (10.0) then 1 else 0);
      Re_On    : array (0 .. 3) of Boolean := [others => False];
      N_On     : array (0 .. 1) of Boolean := [others => False];
      Step     : Real_Type := Zero;
      Seam     : String (1 .. 3) := "   ";
      Seam_Len : Natural := 0;
      Best     : U.Result :=
        (if Plain.Kind /= Success then U.Fail (Plain) else Form (0, 0));
      Have     : Boolean := False;

      function Near (X, At_X, Sd : Real_Type) return Boolean
      is (Sd > Zero and then abs (X - At_X) <= Two * Sd);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      for K in Re_Seam'Range loop
         if Re.Value >= C (Re_Seam (K)) then
            Re0 := K;
         end if;
      end loop;
      Re_On (Re0) := True;
      N_On (N0) := True;
      for K in Re_Seam'Range loop
         if Near (Re.Value, C (Re_Seam (K)), Re.Std_Dev) then
            Re_On (K - 1) := True;
            Re_On (K) := True;
            Step :=
              Real_Type'Max
                (Step,
                 abs (Side_Value
                        (C (Re_Seam (K)), Pr.Value, Pr_Wall.Value, K, N0)
                      - Side_Value
                          (C (Re_Seam (K)),
                           Pr.Value,
                           Pr_Wall.Value,
                           K - 1,
                           N0)));
            Seam := "re ";
            Seam_Len := 2;
         end if;
      end loop;
      if Near (Pr.Value, C (10.0), Pr.Std_Dev) then
         N_On := [True, True];
         Step :=
           Real_Type'Max
             (Step,
              abs (Side_Value (Re.Value, C (10.0), Pr_Wall.Value, Re0, 1)
                   - Side_Value (Re.Value, C (10.0), Pr_Wall.Value, Re0, 0)));
         Seam := "pr ";
         Seam_Len := 2;
      end if;
      for R in Re_On'Range loop
         for N in N_On'Range loop
            if Re_On (R) and then N_On (N) then
               if Have then
                  Best := U.Larger (Best, Form (R, N));
               else
                  Best := Form (R, N);
                  Have := True;
               end if;
            end if;
         end loop;
      end loop;
      if Seam_Len > 0 then
         return U.Across_Seam (Best, Step, Seam (1 .. Seam_Len));
      end if;
      return Best;
   end Zukauskas_Cylinder_Nusselt;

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
           * Pp
           * Vq;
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

   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Churchill_Bernstein_Cylinder_Nusselt (Re.Value, Pr.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R    : constant Real_Type := Re.Value;
         P    : constant Real_Type := Pr.Value;
         W2   : constant Real_Type := Ops.Powf (C (0.4) / P, C (2.0 / 3.0));
         Q    : constant Real_Type := Ops.Powf (R / C (282_000.0), C (0.625));
         T    : constant Real_Type := Plain.Value.Value - C (0.3);
         D_Re : constant Real_Type :=
           T * (C (0.5) / R + C (0.5) * Q / (R * (C (1.0) + Q)));
         D_Pr : constant Real_Type :=
           T * (C (1.0) / (C (3.0) * P) + W2 / (C (6.0) * P * (C (1.0) + W2)));
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr",
              [R, P],
              [Re.Std_Dev, Pr.Std_Dev],
              [-C (Top), -C (Top)],
              [C (Top), C (Top)],
              [D_Re, D_Pr],
              Corr);
      end;
   end Churchill_Bernstein_Cylinder_Nusselt;

   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Sanitjai_Goldstein_Cylinder_Nusselt (Re.Value, Pr.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R    : constant Real_Type := Re.Value;
         P    : constant Real_Type := Pr.Value;
         E    : constant Real_Type :=
           Ops.Powf (C (6.5), -C (5.0)) * Ops.Exp (-R / C (1000.0));
         Pw   : constant Real_Type :=
           Ops.Powf (C (0.031) * Ops.Powf (R, C (0.8)), -C (5.0));
         B    : constant Real_Type := E + Pw;
         Db   : constant Real_Type := -E / C (1000.0) - C (4.0) * Pw / R;
         Bp   : constant Real_Type := Ops.Powf (B, -C (0.2));
         T1   : constant Real_Type :=
           C (0.446) * Ops.Sqrt (R) * Ops.Powf (P, C (0.35));
         T2   : constant Real_Type := C (0.528) * Bp * Ops.Powf (P, C (0.42));
         D_Re : constant Real_Type := C (0.5) * T1 / R - C (0.2) * T2 * Db / B;
         D_Pr : constant Real_Type := (C (0.35) * T1 + C (0.42) * T2) / P;
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr",
              [R, P],
              [Re.Std_Dev, Pr.Std_Dev],
              [C (2.0E3), C (0.7)],
              [C (9.0E4), C (176.0)],
              [D_Re, D_Pr],
              Corr);
      end;
   end Sanitjai_Goldstein_Cylinder_Nusselt;
end Ricemath_Ht_Conv.Cylinder_Sphere;
