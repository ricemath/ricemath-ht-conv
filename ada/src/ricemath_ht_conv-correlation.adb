with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Correlation is
   subtype Real is Real_Type;
   package Ops is new Float_Ops (Real);
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   function Q (V : Real) return Real
   is (Sqrt (Sqrt (V)));
   function "**" (V, E : Real) return Real renames Powf;
   subtype Old is Model range Ac .. Sg;
   function Formula (Id : Old; Re, Pr, V : Real; E : out Real) return Real;
   function Formula (Id : Old; Re, Pr, V : Real; E : out Real) return Real is
      A, F, N, T, B        : Real;
      type Coefficients is array (1 .. 4) of Long_Float;
      Cs                   : constant Coefficients :=
        [0.75, 0.51, 0.26, 0.076];
      Ms                   : constant Coefficients := [0.4, 0.5, 0.6, 0.7];
      I                    : Positive;
      X, S, S2, L2, R2, Nu : Real;
   begin
      E := Zero;
      case Id is
         when Ac | Asph =>
            X := (V - One) * C (0.5);
            A := Q (Pr / (C (0.861) + Pr));
            S := One + V**C ((if Id = Asph then -1.4 else -0.6));
            S2 := S * S;
            if Id = Asph then
               Nu := ((C (0.74) * A) * Q (X * Re)) / (V * S**C (1.25));
               R2 := V * V;
               E := (X / ((R2 * R2) * ((S2 * S2) * S))) * Re;
            else
               B := ((C (0.386) * A) * Ln (V)) * Q (Re);
               Nu := B / (X**C (0.75) * S**C (1.25));
               L2 := Ln (V) * Ln (V);
               E := ((L2 * L2) / ((X * X * X) * ((S2 * S2) * S))) * Re;
            end if;
            return Nu;

         when Cb        =>
            A := (C (0.62) * Sqrt (Re)) * Cbrt (Pr);
            T := Cbrt (C (0.4) / Pr);
            F := (One + (Re / C (282000.0))**C (0.625))**C (0.8);
            return C (0.3) + (A / Q (One + T * T)) * F;

         when Z         =>
            I :=
              1
              + Boolean'Pos (Re >= C (40.0))
              + Boolean'Pos (Re >= C (1000.0))
              + Boolean'Pos (Re >= C (2.0E5));
            N := C ((if Pr <= C (10.0) then 0.37 else 0.36));
            return ((C (Cs (I)) * (Re**C (Ms (I)))) * (Pr**N)) * Q (Pr / V);

         when Wh        =>
            T := Cbrt (Re);
            B := C (0.4) * Sqrt (Re) + C (0.06) * (T * T);
            return Two + (B * (Pr**C (0.4))) * Q (V);

         when Fa        =>
            return
              (C (0.35) + C (0.34) * Sqrt (Re) + C (0.15) * (Re**C (0.58)))
              * (Pr**C (0.3));

         when Pl        =>
            B := C (0.31) * Sqrt (Re) + C (0.11) * (Re**C (0.67));
            return (B * (Pr**C (0.4))) * Q (V);

         when Sg        =>
            T :=
              (C (6.5)**C (-5.0))
              * Exp (-Re / C (1000.0))
              + ((C (0.031) * (Re**C (0.8)))**C (-5.0));
            B := C (0.446) * Sqrt (Re);
            return
              B * (Pr**C (0.35)) + C (0.528) * (T**C (-0.2)) * (Pr**C (0.42));
      end case;
   end Formula;
   function Enclosure_Value (Id : Model; Ra, Pr, H : Real) return Real
   is (case Id is
         when Ho     =>
           (One
            + C (1.44)
              * (if Ra > C (1708.0) then One - C (1708.0) / Ra else Zero))
           + Real'Max (Zero, Cbrt (Ra / C (5830.0)) - One),
         when Gd     => (C (0.069) * Cbrt (Ra)) * (Pr**C (0.074)),
         when Ca     =>
           (if H < Two
            then C (0.18) * (((Pr / (C (0.2) + Pr)) * Ra)**C (0.29))
            else
              (C (0.22) * (((Pr / (C (0.2) + Pr)) * Ra)**C (0.28))) / Q (H)),
         when others =>
           ((C (0.42) * Q (Ra)) * (Pr**C (0.012))) / (H**C (0.3)));
   function Plate_Value (Id : Model; Re, Pr, Rc : Real) return Real;
   function Plate_Value (Id : Model; Re, Pr, Rc : Real) return Real is
      D, Diff, W : Real;
   begin
      case Id is
         when Ll | La | Lq =>
            return
              (C
                 ((case Id is
                     when Ll     => 0.332,
                     when La     => 0.664,
                     when others => 0.453))
               * Sqrt (Re))
              * Cbrt (Pr);

         when Tl | Tq      =>
            return
              (C ((if Id = Tl then 0.0296 else 0.0308)) * (Re**C (0.8)))
              * Cbrt (Pr);

         when Mix          =>
            D := (Re - Rc) / Rc;
            Diff := (Rc**C (0.8)) * Exp_M1 (C (0.8) * Ln_1P (D));
            return (C (0.037) * Diff + C (0.664) * Sqrt (Rc)) * Cbrt (Pr);

         when Co           =>
            W := Cbrt (C (0.0468) / Pr);
            return ((C (0.3387) * Sqrt (Re)) * Cbrt (Pr)) / Q (One + W * W);

         when others       =>
            W := Cbrt (Pr / C (0.0207));
            return ((C (0.886) * Sqrt (Re)) * Sqrt (Pr)) / Q (One + W * W);
      end case;
   end Plate_Value;
   type Bounds is array (1 .. 4) of Long_Float;
   Limits : constant array (Model) of Bounds :=
     [[1.0E2, 1.0E7, 0.0, 0.0],
      [1.0E2, 1.0E4, 0.0, 0.0],
      [0.0, 0.0, 0.0, 0.0],
      [1.0, 1.0E6, 0.7, 500.0],
      [3.5, 7.6E4, 0.71, 380.0],
      [0.1, 1.0E5, 0.0, 0.0],
      [2.0E3, 1.2E5, 1.0, 7.0],
      [2.0E3, 9.0E4, 0.7, 176.0],
      [0.0, 1.0E5, 0.0, 0.0],
      [3.0E5, 7.0E9, 0.0, 0.0],
      [0.0, 1.0E10, 1.0E-3, 1.0E5],
      [1.0E4, 1.0E7, 1.0, 2.0E4],
      [0.0, 5.0E5, 0.6, 0.0],
      [0.0, 5.0E5, 0.6, 0.0],
      [5.0E5, 1.0E8, 0.6, 60.0],
      [0.0, 1.0E8, 0.6, 60.0],
      [0.0, 5.0E5, 0.0, 0.0],
      [0.0, 5.0E5, 0.6, 0.0],
      [5.0E5, 1.0E8, 0.6, 60.0],
      [0.0, 5.0E5, 0.0, 0.0]];
   function Bad (N, R : String) return Estimate_Result
   is (Invalid_Input, N'Length, R'Length, Invalid (N, R));
   function Is_Annular (Id : Model) return Boolean
   is (Id in Ac | Asph);
   function Is_Enclosure (Id : Model) return Boolean
   is (Id in Ho .. Me);
   function First_Name (Id : Model) return String
   is (if Is_Annular (Id) or else Is_Enclosure (Id) then "ra" else "re");
   function Third_Name (Id : Model) return String
   is (case Id is
         when Ac | Asph => "diameter_ratio",
         when Z         => "pr_wall",
         when Wh | Pl   => "viscosity_ratio",
         when Ca | Me   => "h_over_l",
         when Mix       => "re_c",
         when others    => "");
   --  0: all inputs fit; 1, 2, 3: the first, second or third input is bad.
   function Bad_Input (Id : Model; A, B, D : Real) return Natural;
   function Bad_Input (Id : Model; A, B, D : Real) return Natural is
      Ann : constant Boolean := Is_Annular (Id);
      Enc : constant Boolean := Is_Enclosure (Id);
   begin
      if not Is_Finite (A)
        or else (if Ann or Enc then not (A >= Zero) else not (A > Zero))
      then
         return 1;
      elsif Id /= Ho and then (not Is_Finite (B) or else not (B > Zero)) then
         return 2;
      elsif Third_Name (Id) /= ""
        and then (not Is_Finite (D)
                  or else not (D > (if Ann then One else Zero)))
      then
         return 3;
      end if;
      return 0;
   end Bad_Input;
   function Late_Flag (Id : Model; A, B, D : Real) return String;
   function Late_Flag (Id : Model; A, B, D : Real) return String is
   begin
      if Id = Wh and then not (D >= One and D <= C (3.2)) then
         return "viscosity_ratio";
      elsif Id in Co | Cq and then not (A * B >= C (100.0)) then
         return "pe";
      elsif Id in Ca | Me
        and then not (D >= C ((if Id = Ca then 1.0 else 10.0))
                      and D <= C ((if Id = Ca then 10.0 else 40.0)))
      then
         return "h_over_l";
      elsif Id = Mix and then not (D >= C (1.0E5) and D <= C (3.0E6)) then
         return "re_c";
      end if;
      return "";
   end Late_Flag;
   function Range_Flag (Id : Model; A, B, D, R : Real) return String;
   function Range_Flag (Id : Model; A, B, D, R : Real) return String is
      L : constant Bounds := Limits (Id);
   begin
      if not (R >= C (L (1)) and R <= C (L (2)))
        or else (Id = Ca and then not ((B / (C (0.2) + B)) * A >= C (1.0E3)))
        or else (Id = Mix and then not (A - D >= Zero))
        or else (Id = Lq and then A >= C (5.0E5))
      then
         return First_Name (Id);
      elsif not Is_Annular (Id)
        and then Id /= Fa
        and then not (B >= C (L (3)) and (L (4) = 0.0 or else B <= C (L (4))))
      then
         return "pr";
      end if;
      return Late_Flag (Id, A, B, D);
   end Range_Flag;
   function Flag_For (Id : Model; A, B, D, R : Real) return String
   is (if Id = Cb
       then (if A * B >= C (0.2) then "" else "pe")
       else Range_Flag (Id, A, B, D, R));
   function Evaluate (Id : Model; A, B, D : Real) return Estimate_Result is
      Ann      : constant Boolean := Is_Annular (Id);
      Enc      : constant Boolean := Is_Enclosure (Id);
      Pos      : constant String := "must be finite and greater than 0";
      Nonneg   : constant String := "must be finite and at least 0";
      Ratio    : constant String := "must be finite and greater than 1";
      Nu, E, R : Real;
      Reason   : constant String :=
        "the correlation gives no finite value greater than 0 here";
   begin
      case Bad_Input (Id, A, B, D) is
         when 1      =>
            return Bad (First_Name (Id), (if Ann or Enc then Nonneg else Pos));

         when 2      =>
            return Bad ("pr", Pos);

         when 3      =>
            return Bad (Third_Name (Id), (if Ann then Ratio else Pos));

         when others =>
            null;
      end case;
      goto Skip;
      <<Skip>>
      E := Zero;
      Nu :=
        (if Enc
         then Enclosure_Value (Id, A, B, D)
         elsif Id in Ll .. Cq
         then Plate_Value (Id, A, B, D)
         else Formula (Id, A, B, D, E));
      if not Is_Finite (Nu) or else not (Nu > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      end if;
      R := (if Ann then E else A);
      declare
         Flag : constant String := Flag_For (Id, A, B, D, R);
      begin
         return (Success, Flag'Length, 0, (Flag'Length, Nu, Flag));
      end;
   end Evaluate;
   function Factor (R : Real; P, Q : Long_Float) return Scalar_Result is
      Nonneg : constant String := "must be finite and at least 0";
      Name   : constant String := "xi_over_x";
      Less   : constant String := "must be less than 1";
      Reason : constant String := "factor is not finite and greater than zero";
      V      : Real;
   begin
      if not Is_Finite (R) or else not (R >= Zero) then
         return
           (Invalid_Input, Name'Length, Nonneg'Length, Invalid (Name, Nonneg));
      elsif R >= One then
         return
           (Invalid_Input, Name'Length, Less'Length, Invalid (Name, Less));
      end if;
      V := (One - R**C (P))**C (Q);
      if not Is_Finite (V) or else not (V > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      end if;
      return (Success, 0, 0, V);
   end Factor;
end Ricemath_Ht_Conv.Correlation;
