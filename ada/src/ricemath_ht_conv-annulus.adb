with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Annulus
  with SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   subtype Real is Real_Type;
   package Ops is new Float_Ops (Real);
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   function Validate (Ra, Pr, R : Real) return Estimate_Result;
   function Validate (Ra, Pr, R : Real) return Estimate_Result is
      function Bad (Name, Reason : String) return Estimate_Result
      is (Invalid_Input, Name'Length, Reason'Length, Invalid (Name, Reason));
   begin
      if not Is_Finite (Ra) or else not (Ra >= Zero) then
         return Bad ("ra", "must be finite and at least 0");
      elsif not Is_Finite (Pr) or else not (Pr > Zero) then
         return Bad ("pr", "must be finite and greater than 0");
      elsif not Is_Finite (R) or else not (R > One) then
         return Bad ("diameter_ratio", "must be finite and greater than 1");
      end if;
      return (Success, 0, 0, (0, One, ""));
   end Validate;
   function Finish
     (Nu, Effective : Real; Upper : Long_Float) return Estimate_Result;
   function Finish
     (Nu, Effective : Real; Upper : Long_Float) return Estimate_Result
   is
      Reason : constant String :=
        "the correlation gives no finite value greater than 0 here";
   begin
      if not Is_Finite (Nu) or else not (Nu > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      elsif not (Effective >= C (1.0E2) and Effective <= C (Upper)) then
         return (Success, 2, 0, (2, Nu, "ra"));
      end if;
      return (Success, 0, 0, (0, Nu, ""));
   end Finish;
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real) return Estimate_Result
   is
      Checked                        : constant Estimate_Result :=
        Validate (Ra, Pr, Diameter_Ratio);
      R                              : constant Real := Diameter_Ratio;
      X, Q, S, Nu, L2, S2, Effective : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      X := (R - One) * C (0.5);
      Q := Sqrt (Sqrt (Pr / (C (0.861) + Pr)));
      S := One + Powf (R, C (-0.6));
      Nu :=
        (((C (0.386) * Q) * Ln (R)) * Sqrt (Sqrt (Ra)))
        / (Powf (X, C (0.75)) * Powf (S, C (1.25)));
      L2 := Ln (R) * Ln (R);
      S2 := S * S;
      Effective := ((L2 * L2) / ((X * X * X) * ((S2 * S2) * S))) * Ra;
      return Finish (Nu, Effective, 1.0E7);
   end Concentric_Cylinders_Conductivity_Ratio;
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real) return Estimate_Result
   is
      Checked                        : constant Estimate_Result :=
        Validate (Ra, Pr, Diameter_Ratio);
      R                              : constant Real := Diameter_Ratio;
      X, Q, S, Nu, R2, S2, Effective : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      X := (R - One) * C (0.5);
      Q := Sqrt (Sqrt (Pr / (C (0.861) + Pr)));
      S := One + Powf (R, C (-1.4));
      Nu := ((C (0.74) * Q) * Sqrt (Sqrt (X * Ra))) / (R * Powf (S, C (1.25)));
      R2 := R * R;
      S2 := S * S;
      Effective := (X / ((R2 * R2) * ((S2 * S2) * S))) * Ra;
      return Finish (Nu, Effective, 1.0E4);
   end Concentric_Spheres_Conductivity_Ratio;
end Ricemath_Ht_Conv.Annulus;
