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
        (0.023 * Ops64.Powf (To_F64 (Re), 0.8))
        * Ops64.Powf (To_F64 (Pr), N);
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

   function Petukhov_Friction_Factor (Re : Real_Type) return Estimate_Result
   is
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
      return
        Finish (One / (Y * Y), Flag (Re, Rel_Roughness, 4000.0, 0.0));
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
              Finish
                (One / (Y * Y), Flag (Re, Rel_Roughness, 4000.0, 0.0));
         end if;
      end loop;
      return (No_Value, 0, Why'Length, No_Result (Why));
   end Colebrook_Friction_Factor;
end Ricemath_Ht_Conv.Internal_Turbulent;
