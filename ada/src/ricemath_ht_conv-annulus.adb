with Ricemath_Ht_Conv.Float_Ops;
with Ricemath_Ht_Conv.Correlation;

package body Ricemath_Ht_Conv.Annulus
  with SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   subtype Real is Real_Type;
   package Ops is new Float_Ops (Real);
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   function Q (V : Real) return Real
   is (Sqrt (Sqrt (V)));
   function P (V, E : Real) return Real renames Powf;
   package Checks is new Correlation (Numbers);
   function Evaluate
     (Ra, Pr, R : Real; Sphere : Boolean) return Estimate_Result;
   function Evaluate
     (Ra, Pr, R : Real; Sphere : Boolean) return Estimate_Result
   is
      Checked                                 : constant Estimate_Result :=
        Checks.Validate (Ra, Pr, R, "ra", "diameter_ratio", True);
      X, Factor, S, Nu, L2, S2, R2, Effective : Real;
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      X := (R - One) * C (0.5);
      Factor := Q (Pr / (C (0.861) + Pr));
      S := One + P (R, C ((if Sphere then -1.4 else -0.6)));
      S2 := S * S;
      if Sphere then
         Nu := ((C (0.74) * Factor) * Q (X * Ra)) / (R * P (S, C (1.25)));
         R2 := R * R;
         Effective := (X / ((R2 * R2) * ((S2 * S2) * S))) * Ra;
      else
         Nu :=
           (((C (0.386) * Factor) * Ln (R)) * Q (Ra))
           / (P (X, C (0.75)) * P (S, C (1.25)));
         L2 := Ln (R) * Ln (R);
         Effective := ((L2 * L2) / ((X * X * X) * ((S2 * S2) * S))) * Ra;
      end if;
      return
        Checks.Finish
          (Nu,
           (if Effective >= C (1.0E2)
              and then Effective <= C ((if Sphere then 1.0E4 else 1.0E7))
            then ""
            else "ra"));
   end Evaluate;
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real) return Estimate_Result
   is (Evaluate (Ra, Pr, Diameter_Ratio, False));
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real) return Estimate_Result
   is (Evaluate (Ra, Pr, Diameter_Ratio, True));
end Ricemath_Ht_Conv.Annulus;
