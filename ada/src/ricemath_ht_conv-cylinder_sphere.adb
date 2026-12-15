with Ricemath_Ht_Conv.Float_Ops;
with Ricemath_Ht_Conv.Correlation;

package body Ricemath_Ht_Conv.Cylinder_Sphere
  with SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   subtype Real is Real_Type;
   package Ops is new Float_Ops (Real);
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   package Checks is new Correlation (Numbers);
   use Checks;
   type Model is (Bernstein, Zukauskas, Whitaker, Fand, Perkins, Goldstein);
   function Formula (Id : Model; Re, Pr, V : Real) return Real;
   function Formula (Id : Model; Re, Pr, V : Real) return Real is
      A, W, Den, F, N, R13, Inner, Blend : Real;
      Coef, M                            : Long_Float;
   begin
      case Id is
         when Bernstein =>
            A := (C (0.62) * Sqrt (Re)) * Cbrt (Pr);
            W := Cbrt (C (0.4) / Pr);
            Den := Sqrt (Sqrt (One + W * W));
            F := Powf (One + Powf (Re / C (282000.0), C (0.625)), C (0.8));
            return C (0.3) + (A / Den) * F;

         when Zukauskas =>
            Coef :=
              (if Re < C (40.0)
               then 0.75
               elsif Re < C (1000.0)
               then 0.51
               elsif Re < C (2.0E5)
               then 0.26
               else 0.076);
            M :=
              (if Re < C (40.0)
               then 0.4
               elsif Re < C (1000.0)
               then 0.5
               elsif Re < C (2.0E5)
               then 0.6
               else 0.7);
            N := C ((if Pr <= C (10.0) then 0.37 else 0.36));
            return
              ((C (Coef) * Powf (Re, C (M))) * Powf (Pr, N))
              * Sqrt (Sqrt (Pr / V));

         when Whitaker  =>
            R13 := Cbrt (Re);
            Inner := C (0.4) * Sqrt (Re) + C (0.06) * (R13 * R13);
            return Two + (Inner * Powf (Pr, C (0.4))) * Sqrt (Sqrt (V));

         when Fand      =>
            return
              (C (0.35)
               + C (0.34) * Sqrt (Re)
               + C (0.15) * Powf (Re, C (0.58)))
              * Powf (Pr, C (0.3));

         when Perkins   =>
            return
              (C (0.31) * Sqrt (Re) + C (0.11) * Powf (Re, C (0.67)))
              * Powf (Pr, C (0.4))
              * Sqrt (Sqrt (V));

         when Goldstein =>
            Blend :=
              Powf (C (6.5), C (-5.0))
              * Exp (-Re / C (1000.0))
              + Powf (C (0.031) * Powf (Re, C (0.8)), C (-5.0));
            return
              C (0.446)
              * Sqrt (Re)
              * Powf (Pr, C (0.35))
              + C (0.528) * Powf (Blend, C (-0.2)) * Powf (Pr, C (0.42));
      end case;
   end Formula;
   function Evaluate (Id : Model; Re, Pr, V : Real) return Estimate_Result;
   function Evaluate (Id : Model; Re, Pr, V : Real) return Estimate_Result is
      Third   : constant String :=
        (if Id = Zukauskas
         then "pr_wall"
         elsif Id in Whitaker | Perkins
         then "viscosity_ratio"
         else "");
      Checked : constant Estimate_Result := Validate (Re, Pr, V, "re", Third);
      type Bounds is array (1 .. 4) of Long_Float;
      Limits  : constant array (Model) of Bounds :=
        [[0.0, 0.0, 0.0, 0.0],
         [1.0, 1.0E6, 0.7, 500.0],
         [3.5, 7.6E4, 0.71, 380.0],
         [0.1, 1.0E5, 0.0, 0.0],
         [2.0E3, 1.2E5, 1.0, 7.0],
         [2.0E3, 9.0E4, 0.7, 176.0]];
      B       : constant Bounds := Limits (Id);
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      return
        Finish
          (Formula (Id, Re, Pr, V),
           (if Id = Bernstein
            then (if Re * Pr >= C (0.2) then "" else "pe")
            elsif not (Re >= C (B (1)) and Re <= C (B (2)))
            then "re"
            elsif Id /= Fand and then not (Pr >= C (B (3)) and Pr <= C (B (4)))
            then "pr"
            elsif Id = Whitaker and then not (V >= One and V <= C (3.2))
            then "viscosity_ratio"
            else ""));
   end Evaluate;
   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : Real) return Estimate_Result
   is (Evaluate (Bernstein, Re, Pr, One));
   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : Real) return Estimate_Result
   is (Evaluate (Zukauskas, Re, Pr, Pr_Wall));
   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : Real) return Estimate_Result
   is (Evaluate (Whitaker, Re, Pr, Viscosity_Ratio));
   function Fand_Cylinder_Nusselt (Re, Pr : Real) return Estimate_Result
   is (Evaluate (Fand, Re, Pr, One));
   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : Real) return Estimate_Result
   is (Evaluate (Perkins, Re, Pr, Viscosity_Ratio));
   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : Real) return Estimate_Result
   is (Evaluate (Goldstein, Re, Pr, One));
end Ricemath_Ht_Conv.Cylinder_Sphere;
