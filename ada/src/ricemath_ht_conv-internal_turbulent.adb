with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Internal_Turbulent is
   subtype Real is Real_Type;
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real);
   package Ops64 is new Float_Ops (Long_Float);
   use Chk;
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;

   function Dittus_Boelter_Nusselt
     (Re, Pr : Real_Type; Flow : Heat_Flow) return Estimate_Result
   is
      N  : constant Long_Float := (if Flow = To_Fluid then 0.4 else 0.3);
      Nu : Long_Float;
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      end if;
      Nu :=
        (0.023 * Ops64.Powf (To_F64 (Re), 0.8)) * Ops64.Powf (To_F64 (Pr), N);
      return
        Finish
          (C (Nu),
           (if Outside (Re, 1.0E4, Long_Float'Last)
            then "re"
            elsif Outside (Pr, 0.6, 160.0)
            then "pr"
            else ""));
   end Dittus_Boelter_Nusselt;

   function Gnielinski_Nusselt (Re, Pr, Fd : Real_Type) return Estimate_Result
   is
      F8, Num, Den, Nu : Real;
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      elsif Is_Bad (Fd, False) then
         return Bad ("fd", False);
      end if;
      F8 := Fd / C (8.0);
      Num := (F8 * (Re - C (1000.0))) * Pr;
      Den :=
        One
        + (C (12.7) * Sqrt (F8))
          * Exp_M1 (C (Long_Float'(2.0) / Long_Float'(3.0)) * Ln (Pr));
      Nu := (if Num > Zero and then Den > Zero then Num / Den else Nan);
      return
        Finish
          (Nu,
           (if Outside (Re, 3000.0, 5.0E6)
            then "re"
            elsif Outside (Pr, 0.5, 2000.0)
            then "pr"
            else ""));
   end Gnielinski_Nusselt;

   function Petukhov_Friction_Factor (Re : Real_Type) return Estimate_Result is
      B  : Real;
      Fd : Real;
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      end if;
      B := C (0.790) * Ln (Re) - C (1.64);
      Fd := (if B > Zero then One / (B * B) else Nan);
      return Finish (Fd, (if Outside (Re, 3000.0, 5.0E6) then "re" else ""));
   end Petukhov_Friction_Factor;

   --  The Haaland value, also the Colebrook start.
   function Haaland_Y (Re, Rr : Real) return Real
   is (-C (1.8)
       * (Ln (Powf (Rr / C (3.7), C (1.11)) + C (6.9) / Re) / Ln (C (10.0))));

   function Check_Pair (Re, Rr : Real) return Estimate_Result
   is (if Is_Bad (Re, False)
       then Bad ("re", False)
       elsif Is_Bad (Rr, True)
       then Bad ("rel_roughness", True)
       else Finish (One, ""));

   function Flag (Re, Rr : Real; Re_Lo, Rr_Lo : Long_Float) return String
   is (if Outside (Re, Re_Lo, 1.0E8)
       then "re"
       elsif Outside (Rr, Rr_Lo, 0.05)
       then "rel_roughness"
       else "");

   function Haaland_Friction_Factor
     (Re, Rel_Roughness : Real_Type) return Estimate_Result
   is
      Check : constant Estimate_Result := Check_Pair (Re, Rel_Roughness);
      Y     : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Y := Haaland_Y (Re, Rel_Roughness);
      return Finish (One / (Y * Y), Flag (Re, Rel_Roughness, 4000.0, 0.0));
   end Haaland_Friction_Factor;

   function Swamee_Jain_Friction_Factor
     (Re, Rel_Roughness : Real_Type) return Estimate_Result
   is
      Check : constant Estimate_Result := Check_Pair (Re, Rel_Roughness);
      B     : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      B :=
        Ln (Rel_Roughness / C (3.7) + C (5.74) / Powf (Re, C (0.9)))
        / Ln (C (10.0));
      return
        Finish (C (0.25) / (B * B), Flag (Re, Rel_Roughness, 5000.0, 1.0E-6));
   end Swamee_Jain_Friction_Factor;

   function Colebrook_Friction_Factor
     (Re, Rel_Roughness : Real_Type) return Estimate_Result
   is
      Check    : constant Estimate_Result := Check_Pair (Re, Rel_Roughness);
      Y, A, Dy : Real;
      L10      : constant Real := Ln (C (10.0));
      Why      : constant String := "Colebrook iteration did not converge";
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      Y := Haaland_Y (Re, Rel_Roughness);
      for Step in 1 .. 50 loop
         A := Rel_Roughness / C (3.7) + C (2.51) * Y / Re;
         Dy :=
           (Y + Two * (Ln (A) / L10))
           / (One + (Two * (C (2.51) / Re)) / (L10 * A));
         Y := Y - Dy;
         if Abs_Of (Dy) <= C (4.0) * Epsilon * Y
           and then Y > Zero
           and then Is_Finite (Y)
         then
            return
              Finish (One / (Y * Y), Flag (Re, Rel_Roughness, 4000.0, 0.0));
         end if;
      end loop;
      return (No_Value, 0, Why'Length, No_Result (Why));
   end Colebrook_Friction_Factor;

   --  Numbers with an uncertainty. The value is the plain value; the
   --  gradient is the closed form of each correlation above.
   No_Low  : constant Real := -Max;
   No_High : constant Real := Max;

   function Dittus_Boelter_Nusselt
     (Re, Pr : U.Measured;
      Flow   : Heat_Flow;
      Corr   : U.Correlation := U.No_Correlation) return U.Result
   is
      P : constant Estimate_Result :=
        Dittus_Boelter_Nusselt (Re.Value, Pr.Value, Flow);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      declare
         Nu : constant Real := P.Value.Value;
         N  : constant Real := (if Flow = To_Fluid then C (0.4) else C (0.3));
      begin
         return
           U.Combine
             (Nu,
              "re,pr",
              [Re.Value, Pr.Value],
              [Re.Std_Dev, Pr.Std_Dev],
              [C (1.0E4), C (0.6)],
              [No_High, C (160.0)],
              [C (0.8) * Nu / Re.Value, N * Nu / Pr.Value],
              Corr);
      end;
   end Dittus_Boelter_Nusselt;

   function Gnielinski_Nusselt
     (Re, Pr, Fd : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      P : constant Estimate_Result :=
        Gnielinski_Nusselt (Re.Value, Pr.Value, Fd.Value);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      declare
         Nu   : constant Real := P.Value.Value;
         F8   : constant Real := Fd.Value / C (8.0);
         S8   : constant Real := Sqrt (F8);
         Q    : constant Real := Powf (Pr.Value, C (Long_Float'(2.0) / 3.0));
         Den  : constant Real := One + (C (12.7) * S8) * (Q - One);
         D_Pr : constant Real :=
           Nu
           / Pr.Value
           - (Nu / Den)
             * ((C (12.7) * S8) * (C (Long_Float'(2.0) / 3.0) * Q / Pr.Value));
         D_F8 : constant Real :=
           Nu / F8 - (Nu / Den) * (C (12.7) * (Q - One) * Half / S8);
      begin
         return
           U.Combine
             (Nu,
              "re,pr,fd",
              [Re.Value, Pr.Value, Fd.Value],
              [Re.Std_Dev, Pr.Std_Dev, Fd.Std_Dev],
              [C (3000.0), C (0.5), No_Low],
              [C (5.0E6), C (2000.0), No_High],
              [Nu / (Re.Value - C (1000.0)), D_Pr, D_F8 / C (8.0)],
              Corr);
      end;
   end Gnielinski_Nusselt;

   function Petukhov_Friction_Factor (Re : U.Measured) return U.Result is
      P : constant Estimate_Result := Petukhov_Friction_Factor (Re.Value);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      declare
         Fd : constant Real := P.Value.Value;
         B  : constant Real := C (0.790) * Ln (Re.Value) - C (1.64);
      begin
         return
           U.Combine
             (Fd,
              "re",
              [Re.Value],
              [Re.Std_Dev],
              [C (3000.0)],
              [C (5.0E6)],
              [-(Two * Fd * C (0.790)) / (B * Re.Value)],
              U.No_Correlation);
      end;
   end Petukhov_Friction_Factor;

   function Haaland_Friction_Factor
     (Re, Rel_Roughness : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      P : constant Estimate_Result :=
        Haaland_Friction_Factor (Re.Value, Rel_Roughness.Value);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      declare
         Fd   : constant Real := P.Value.Value;
         Rr   : constant Real := Rel_Roughness.Value;
         Y    : constant Real := Haaland_Y (Re.Value, Rr);
         T    : constant Real := Powf (Rr / C (3.7), C (1.11));
         S    : constant Real := T + C (6.9) / Re.Value;
         K    : constant Real := -C (1.8) / (Ln (C (10.0)) * S);
         D_Re : constant Real := K * (-(C (6.9) / (Re.Value * Re.Value)));
         D_Rr : constant Real :=
           (if Rr > Zero then K * (C (1.11) * T / Rr) else Zero);
         F    : constant Real := -(Two * Fd) / Y;
      begin
         return
           U.Combine
             (Fd,
              "re,rel_roughness",
              [Re.Value, Rr],
              [Re.Std_Dev, Rel_Roughness.Std_Dev],
              [C (4000.0), Zero],
              [C (1.0E8), C (0.05)],
              [F * D_Re, F * D_Rr],
              Corr);
      end;
   end Haaland_Friction_Factor;

   function Swamee_Jain_Friction_Factor
     (Re, Rel_Roughness : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      P : constant Estimate_Result :=
        Swamee_Jain_Friction_Factor (Re.Value, Rel_Roughness.Value);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      declare
         Fd   : constant Real := P.Value.Value;
         Rr   : constant Real := Rel_Roughness.Value;
         W    : constant Real := C (5.74) / Powf (Re.Value, C (0.9));
         A    : constant Real := Rr / C (3.7) + W;
         L10  : constant Real := Ln (C (10.0));
         B    : constant Real := Ln (A) / L10;
         F    : constant Real := -(Two * Fd) / B;
         D_Re : constant Real := F * ((-(C (0.9) * W) / Re.Value) / (A * L10));
         D_Rr : constant Real := F * ((One / C (3.7)) / (A * L10));
      begin
         return
           U.Combine
             (Fd,
              "re,rel_roughness",
              [Re.Value, Rr],
              [Re.Std_Dev, Rel_Roughness.Std_Dev],
              [C (5000.0), C (1.0E-6)],
              [C (1.0E8), C (0.05)],
              [D_Re, D_Rr],
              Corr);
      end;
   end Swamee_Jain_Friction_Factor;
   function Colebrook_Friction_Factor
     (Re, Rel_Roughness : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      P : constant Estimate_Result :=
        Colebrook_Friction_Factor (Re.Value, Rel_Roughness.Value);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      declare
         Fd  : constant Real := P.Value.Value;
         Y   : constant Real := One / Sqrt (Fd);
         L10 : constant Real := Ln (C (10.0));
         A   : constant Real :=
           Rel_Roughness.Value / C (3.7) + C (2.51) * Y / Re.Value;
         K   : constant Real := Two / (L10 * A);
         Fy  : constant Real := One + K * (C (2.51) / Re.Value);
         F_Re : constant Real :=
           -(K * (C (2.51) * Y / (Re.Value * Re.Value)));
         F_Rr : constant Real := K / C (3.7);
         S   : constant Real := -(Two / (Y * Y * Y));
      begin
         return
           U.Combine
             (Fd,
              "re,rel_roughness",
              [Re.Value, Rel_Roughness.Value],
              [Re.Std_Dev, Rel_Roughness.Std_Dev],
              [C (4000.0), Zero],
              [C (1.0E8), C (0.05)],
              [S * (-F_Re / Fy), S * (-F_Rr / Fy)],
              Corr);
      end;
   end Colebrook_Friction_Factor;

end Ricemath_Ht_Conv.Internal_Turbulent;
