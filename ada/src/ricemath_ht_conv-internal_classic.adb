with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Internal_Classic is
   subtype Real is Real_Type;
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real);
   use Chk;
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   Top : constant Long_Float := Long_Float'Last;

   function Pe_Flag (Pe : Real) return String
   is (if Outside (Pe, 100.0, 1.0E4) then "pe" else "");

   function Sieder_Tate_Turbulent_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result is
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      elsif Is_Bad (Viscosity_Ratio, False) then
         return Bad ("viscosity_ratio", False);
      end if;
      return
        Finish
          (((C (0.027) * Powf (Re, C (0.8))) * Cbrt (Pr))
           * Powf (Viscosity_Ratio, C (0.14)),
           (if Outside (Re, 1.0E4, Top)
            then "re"
            elsif Outside (Pr, 0.7, 16700.0)
            then "pr"
            else ""));
   end Sieder_Tate_Turbulent_Nusselt;

   function Colburn_Nusselt (Re, Pr : Real_Type) return Estimate_Result is
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      end if;
      return
        Finish
          ((C (0.023) * Powf (Re, C (0.8))) * Cbrt (Pr),
           (if Outside (Re, 1.0E4, Top)
            then "re"
            elsif Outside (Pr, 0.7, 160.0)
            then "pr"
            else ""));
   end Colburn_Nusselt;

   function Petukhov_Nusselt (Re, Pr, Fd : Real_Type) return Estimate_Result is
      F8, Den, Nu : Real;
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      elsif Is_Bad (Fd, False) then
         return Bad ("fd", False);
      end if;
      F8 := Fd / C (8.0);
      Den :=
        C (1.07)
        + (C (12.7) * Sqrt (F8))
          * Exp_M1 (C (Long_Float'(2.0) / Long_Float'(3.0)) * Ln (Pr));
      Nu := (if Den > Zero then ((F8 * Re) * Pr) / Den else Nan);
      return
        Finish
          (Nu,
           (if Outside (Re, 1.0E4, 5.0E6)
            then "re"
            elsif Outside (Pr, 0.5, 2000.0)
            then "pr"
            else ""));
   end Petukhov_Nusselt;

   function Pe_Linear (Pe : Real; A, B, P : Long_Float) return Estimate_Result
   is (if Is_Bad (Pe, True)
       then Bad ("pe", True)
       else Finish (C (A) + (C (B) * Powf (Pe, C (P))), Pe_Flag (Pe)));

   function Seban_Shimazaki_Nusselt (Pe : Real_Type) return Estimate_Result
   is (Pe_Linear (Pe, 5.0, 0.025, 0.8));
   function Skupinski_Nusselt (Pe : Real_Type) return Estimate_Result
   is (Pe_Linear (Pe, 4.82, 0.0185, 0.827));
   function Lyon_Nusselt (Pe : Real_Type) return Estimate_Result
   is (Pe_Linear (Pe, 7.0, 0.025, 0.8));
end Ricemath_Ht_Conv.Internal_Classic;
