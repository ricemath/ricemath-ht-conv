with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Natural_External is
   subtype Real is Real_Type;
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real);
   use Chk;
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;

   function Psi (Pr : Real; A, Exponent : Long_Float) return Real
   is (Powf (One + Powf (C (A) / Pr, C (0.5625)), C (Exponent)));

   function Checked_Inputs (Ra, Pr : Real) return Estimate_Result
   is (if Is_Bad (Ra, True)
       then Bad ("ra", True)
       elsif Is_Bad (Pr, False)
       then Bad ("pr", False)
       else Finish (One, ""));

   function Churchill_Chu_Vertical_Plate_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result
   is
      Check : constant Estimate_Result := Checked_Inputs (Ra, Pr);
      T     : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      T :=
        C (0.825)
        + (C (0.387) * Sqrt (Cbrt (Ra)))
          / Psi (Pr, 0.492, Long_Float'(8.0) / Long_Float'(27.0));
      return
        Finish (T * T, (if Outside (Ra, 0.0, 1.0E12) then "ra" else ""));
   end Churchill_Chu_Vertical_Plate_Nusselt;

   function Churchill_Chu_Vertical_Plate_Laminar_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result
   is
      Check : constant Estimate_Result := Checked_Inputs (Ra, Pr);
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      return
        Finish
          (C (0.68)
           + (C (0.670) * Sqrt (Sqrt (Ra)))
             / Psi (Pr, 0.492, Long_Float'(4.0) / Long_Float'(9.0)),
           (if Outside (Ra, 0.0, 1.0E9) then "ra" else ""));
   end Churchill_Chu_Vertical_Plate_Laminar_Nusselt;

   function Churchill_Chu_Horizontal_Cylinder_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result
   is
      Check : constant Estimate_Result := Checked_Inputs (Ra, Pr);
      T     : Real;
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      T :=
        C (0.60)
        + (C (0.387) * Sqrt (Cbrt (Ra)))
          / Psi (Pr, 0.559, Long_Float'(8.0) / Long_Float'(27.0));
      return
        Finish (T * T, (if Outside (Ra, 0.0, 1.0E12) then "ra" else ""));
   end Churchill_Chu_Horizontal_Cylinder_Nusselt;

   function Churchill_Sphere_Natural_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result
   is
      Check : constant Estimate_Result := Checked_Inputs (Ra, Pr);
   begin
      if Check.Kind /= Success then
         return Check;
      end if;
      return
        Finish
          (C (2.0)
           + (C (0.589) * Sqrt (Sqrt (Ra)))
             / Psi (Pr, 0.469, Long_Float'(4.0) / Long_Float'(9.0)),
           (if Outside (Ra, 0.0, 1.0E11)
            then "ra"
            elsif Outside (Pr, 0.7, Long_Float'Last)
            then "pr"
            else ""));
   end Churchill_Sphere_Natural_Nusselt;
end Ricemath_Ht_Conv.Natural_External;
