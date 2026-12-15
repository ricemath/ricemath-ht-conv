with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Correlation is
   subtype Real is Real_Type;
   package Ops is new Float_Ops (Real);
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   function Q (V : Real) return Real
   is (Sqrt (Sqrt (V)));
   function "**" (V, E : Real) return Real renames Powf;
   function Validate
     (A, B, D : Real; First, Third : String; Annulus : Boolean)
      return Estimate_Result;
   function Validate
     (A, B, D : Real; First, Third : String; Annulus : Boolean)
      return Estimate_Result
   is
      Pos    : constant String := "must be finite and greater than 0";
      Nonneg : constant String := "must be finite and at least 0";
      Ratio  : constant String := "must be finite and greater than 1";
      function Bad (N, R : String) return Estimate_Result
      is (Invalid_Input, N'Length, R'Length, Invalid (N, R));
      Good_A : constant Boolean := (if Annulus then A >= Zero else A > Zero);
      Good_D : constant Boolean := D > (if Annulus then One else Zero);
   begin
      if not Is_Finite (A) or else not Good_A then
         return Bad (First, (if Annulus then Nonneg else Pos));
      elsif not Is_Finite (B) or else not (B > Zero) then
         return Bad ("pr", Pos);
      elsif Third /= "" and then (not Is_Finite (D) or else not Good_D) then
         return Bad (Third, (if Annulus then Ratio else Pos));
      end if;
      return (Success, 0, 0, (0, One, ""));
   end Validate;
   function Formula
     (Id : Model; Re, Pr, V : Real; Effective : out Real) return Real;
   function Formula
     (Id : Model; Re, Pr, V : Real; Effective : out Real) return Real
   is
      A, W, Den, F, N, R13, Inner, Blend : Real;
      Coef, M                            : Long_Float;
      type Coefficients is array (1 .. 4) of Long_Float;
      Cs                                 : constant Coefficients :=
        [0.75, 0.51, 0.26, 0.076];
      Ms                                 : constant Coefficients :=
        [0.4, 0.5, 0.6, 0.7];
      I                                  : Positive;
      X, S, S2, L2, R2, Nu               : Real;
   begin
      Effective := Zero;
      case Id is
         when Cylinders | Spheres =>
            X := (V - One) * C (0.5);
            A := Q (Pr / (C (0.861) + Pr));
            S := One + V**C ((if Id = Spheres then -1.4 else -0.6));
            S2 := S * S;
            if Id = Spheres then
               Nu := ((C (0.74) * A) * Q (X * Re)) / (V * S**C (1.25));
               R2 := V * V;
               Effective := (X / ((R2 * R2) * ((S2 * S2) * S))) * Re;
            else
               Nu :=
                 (((C (0.386) * A) * Ln (V)) * Q (Re))
                 / (X**C (0.75) * S**C (1.25));
               L2 := Ln (V) * Ln (V);
               Effective := ((L2 * L2) / ((X * X * X) * ((S2 * S2) * S))) * Re;
            end if;
            return Nu;

         when Bernstein           =>
            A := (C (0.62) * Sqrt (Re)) * Cbrt (Pr);
            W := Cbrt (C (0.4) / Pr);
            Den := Q (One + W * W);
            F := (One + (Re / C (282000.0))**C (0.625))**C (0.8);
            return C (0.3) + (A / Den) * F;

         when Zukauskas           =>
            I :=
              (if Re < C (40.0)
               then 1
               elsif Re < C (1000.0)
               then 2
               elsif Re < C (2.0E5)
               then 3
               else 4);
            Coef := Cs (I);
            M := Ms (I);
            N := C ((if Pr <= C (10.0) then 0.37 else 0.36));
            return ((C (Coef) * (Re**C (M))) * (Pr**N)) * Q (Pr / V);

         when Whitaker            =>
            R13 := Cbrt (Re);
            Inner := C (0.4) * Sqrt (Re) + C (0.06) * (R13 * R13);
            return Two + (Inner * (Pr**C (0.4))) * Q (V);

         when Fand                =>
            return
              (C (0.35) + C (0.34) * Sqrt (Re) + C (0.15) * (Re**C (0.58)))
              * (Pr**C (0.3));

         when Perkins             =>
            return
              (C (0.31) * Sqrt (Re) + C (0.11) * (Re**C (0.67)))
              * (Pr**C (0.4))
              * Q (V);

         when Goldstein           =>
            Blend :=
              (C (6.5)**C (-5.0))
              * Exp (-Re / C (1000.0))
              + ((C (0.031) * (Re**C (0.8)))**C (-5.0));
            return
              C (0.446)
              * Sqrt (Re)
              * (Pr**C (0.35))
              + C (0.528) * (Blend**C (-0.2)) * (Pr**C (0.42));
      end case;
   end Formula;
   function Evaluate (Id : Model; A, B, D : Real) return Estimate_Result is
      Ann              : constant Boolean := Id in Cylinders | Spheres;
      First            : constant String := (if Ann then "ra" else "re");
      Third            : constant String :=
        (if Ann
         then "diameter_ratio"
         elsif Id = Zukauskas
         then "pr_wall"
         elsif Id in Whitaker | Perkins
         then "viscosity_ratio"
         else "");
      Checked          : constant Estimate_Result :=
        Validate (A, B, D, First, Third, Ann);
      type Bounds is array (1 .. 4) of Long_Float;
      Limits           : constant array (Model) of Bounds :=
        [[1.0E2, 1.0E7, 0.0, 0.0],
         [1.0E2, 1.0E4, 0.0, 0.0],
         [0.0, 0.0, 0.0, 0.0],
         [1.0, 1.0E6, 0.7, 500.0],
         [3.5, 7.6E4, 0.71, 380.0],
         [0.1, 1.0E5, 0.0, 0.0],
         [2.0E3, 1.2E5, 1.0, 7.0],
         [2.0E3, 9.0E4, 0.7, 176.0]];
      L                : constant Bounds := Limits (Id);
      Nu, Effective, R : Real;
      Reason           : constant String :=
        "the correlation gives no finite value greater than 0 here";
   begin
      if Checked.Kind /= Success then
         return Checked;
      end if;
      Nu := Formula (Id, A, B, D, Effective);
      if not Is_Finite (Nu) or else not (Nu > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      end if;
      R := (if Ann then Effective else A);
      declare
         Flag : constant String :=
           (if Id = Bernstein
            then (if A * B >= C (0.2) then "" else "pe")
            elsif not (R >= C (L (1)) and R <= C (L (2)))
            then First
            elsif not Ann
              and Id /= Fand
              and then not (B >= C (L (3)) and B <= C (L (4)))
            then "pr"
            elsif Id = Whitaker and then not (D >= One and D <= C (3.2))
            then "viscosity_ratio"
            else "");
      begin
         return (Success, Flag'Length, 0, (Flag'Length, Nu, Flag));
      end;
   end Evaluate;
end Ricemath_Ht_Conv.Correlation;
