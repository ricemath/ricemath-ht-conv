with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Cylinder_Sphere
  with SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   subtype Real is Real_Type;
   package Ops is new Float_Ops (Real);
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   function Validate
     (Re, Pr, Third : Real; Name : String) return Estimate_Result;
   function Validate
     (Re, Pr, Third : Real; Name : String) return Estimate_Result
   is
      Reason : constant String := "must be finite and greater than 0";
      function Bad (Field : String) return Estimate_Result
      is (Invalid_Input, Field'Length, Reason'Length, Invalid (Field, Reason));
   begin
      if not Is_Finite (Re) or else not (Re > Zero) then
         return Bad ("re");
      elsif not Is_Finite (Pr) or else not (Pr > Zero) then
         return Bad ("pr");
      elsif Name /= ""
        and then (not Is_Finite (Third) or else not (Third > Zero))
      then
         return Bad (Name);
      end if;
      return (Success, 0, 0, (0, One, ""));
   end Validate;
   function Flag (Name : String; V : Real; Lo, Hi : Long_Float) return String;
   function Flag (Name : String; V : Real; Lo, Hi : Long_Float) return String
   is (if V >= C (Lo) and V <= C (Hi) then "" else Name);
   function Finish (Nu : Real; Name : String) return Estimate_Result;
   function Finish (Nu : Real; Name : String) return Estimate_Result is
      Reason : constant String :=
        "the correlation gives no finite value greater than 0 here";
   begin
      if not Is_Finite (Nu) or else not (Nu > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      end if;
      return (Success, Name'Length, 0, (Name'Length, Nu, Name));
   end Finish;
   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : Real) return Estimate_Result
   is
      Checked          : constant Estimate_Result :=
        Validate (Re, Pr, One, "");
      A, W, Den, F, Nu : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      A := (C (0.62) * Sqrt (Re)) * Cbrt (Pr);
      W := Cbrt (C (0.4) / Pr);
      Den := Sqrt (Sqrt (One + W * W));
      F := Powf (One + Powf (Re / C (282000.0), C (0.625)), C (0.8));
      Nu := C (0.3) + (A / Den) * F;
      return Finish (Nu, (if Re * Pr >= C (0.2) then "" else "pe"));
   end Churchill_Bernstein_Cylinder_Nusselt;
   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : Real) return Estimate_Result
   is
      Checked : constant Estimate_Result :=
        Validate (Re, Pr, Pr_Wall, "pr_wall");
      Coef, M : Long_Float;
      N, Nu   : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      if Re < C (40.0) then
         Coef := 0.75;
         M := 0.4;
      elsif Re < C (1000.0) then
         Coef := 0.51;
         M := 0.5;
      elsif Re < C (2.0E5) then
         Coef := 0.26;
         M := 0.6;
      else
         Coef := 0.076;
         M := 0.7;
      end if;
      N := C ((if Pr <= C (10.0) then 0.37 else 0.36));
      Nu :=
        ((C (Coef) * Powf (Re, C (M))) * Powf (Pr, N))
        * Sqrt (Sqrt (Pr / Pr_Wall));
      return
        Finish
          (Nu,
           (if Flag ("re", Re, 1.0, 1.0E6) /= ""
            then "re"
            else Flag ("pr", Pr, 0.7, 500.0)));
   end Zukauskas_Cylinder_Nusselt;
   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : Real) return Estimate_Result
   is
      Checked        : constant Estimate_Result :=
        Validate (Re, Pr, Viscosity_Ratio, "viscosity_ratio");
      R13, Inner, Nu : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      R13 := Cbrt (Re);
      Inner := C (0.4) * Sqrt (Re) + C (0.06) * (R13 * R13);
      Nu := Two + (Inner * Powf (Pr, C (0.4))) * Sqrt (Sqrt (Viscosity_Ratio));
      return
        Finish
          (Nu,
           (if Flag ("re", Re, 3.5, 7.6E4) /= ""
            then "re"
            elsif Flag ("pr", Pr, 0.71, 380.0) /= ""
            then "pr"
            else Flag ("viscosity_ratio", Viscosity_Ratio, 1.0, 3.2)));
   end Whitaker_Sphere_Nusselt;
   function Fand_Cylinder_Nusselt (Re, Pr : Real) return Estimate_Result is
      Checked : constant Estimate_Result := Validate (Re, Pr, One, "");
      Nu      : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      Nu :=
        (C (0.35) + C (0.34) * Sqrt (Re) + C (0.15) * Powf (Re, C (0.58)))
        * Powf (Pr, C (0.3));
      return Finish (Nu, Flag ("re", Re, 0.1, 1.0E5));
   end Fand_Cylinder_Nusselt;
   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : Real) return Estimate_Result
   is
      Checked : constant Estimate_Result :=
        Validate (Re, Pr, Viscosity_Ratio, "viscosity_ratio");
      Nu      : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      Nu :=
        (C (0.31) * Sqrt (Re) + C (0.11) * Powf (Re, C (0.67)))
        * Powf (Pr, C (0.4))
        * Sqrt (Sqrt (Viscosity_Ratio));
      return
        Finish
          (Nu,
           (if Flag ("re", Re, 2.0E3, 1.2E5) /= ""
            then "re"
            else Flag ("pr", Pr, 1.0, 7.0)));
   end Perkins_Leppert_Cylinder_Nusselt;
   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : Real) return Estimate_Result
   is
      Checked   : constant Estimate_Result := Validate (Re, Pr, One, "");
      Blend, Nu : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      Blend :=
        Powf (C (6.5), C (-5.0))
        * Exp (-Re / C (1000.0))
        + Powf (C (0.031) * Powf (Re, C (0.8)), C (-5.0));
      Nu :=
        C (0.446)
        * Sqrt (Re)
        * Powf (Pr, C (0.35))
        + C (0.528) * Powf (Blend, C (-0.2)) * Powf (Pr, C (0.42));
      return
        Finish
          (Nu,
           (if Flag ("re", Re, 2.0E3, 9.0E4) /= ""
            then "re"
            else Flag ("pr", Pr, 0.7, 176.0)));
   end Sanitjai_Goldstein_Cylinder_Nusselt;
end Ricemath_Ht_Conv.Cylinder_Sphere;
