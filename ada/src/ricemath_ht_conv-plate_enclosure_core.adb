with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Plate_Enclosure_Core is
   subtype Real is Real_Type;
   package Ops is new Float_Ops (Real);
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   function "**" (V, P : Real) return Real renames Powf;
   Positive_Reason    : constant String := "must be finite and greater than 0";
   Nonnegative_Reason : constant String := "must be finite and at least 0";
   No_Value_Reason    : constant String :=
     "the correlation gives no finite value greater than 0 here";
   function Bad (N, R : String) return Estimate_Result
   is (Invalid_Input, N'Length, R'Length, Invalid (N, R));
   function Enclosure_Value (Id : Model; Ra, Pr, H : Real) return Real;
   function Enclosure_Value (Id : Model; Ra, Pr, H : Real) return Real is
      T1, T2, G : Real;
   begin
      case Id is
         when Ho     =>
            T1 := (if Ra > C (1708.0) then One - C (1708.0) / Ra else Zero);
            T2 := Cbrt (Ra / C (5830.0)) - One;
            T2 := (if T2 > Zero then T2 else Zero);
            return (One + C (1.44) * T1) + T2;

         when Gd     =>
            return (C (0.069) * Cbrt (Ra)) * (Pr**C (0.074));

         when Ca     =>
            G := (Pr / (C (0.2) + Pr)) * Ra;
            if H < Two then
               return C (0.18) * (G**C (0.29));
            end if;
            return (C (0.22) * (G**C (0.28))) / Sqrt (Sqrt (H));

         when others =>
            return
              ((C (0.42) * Sqrt (Sqrt (Ra))) * (Pr**C (0.012))) / (H**C (0.3));
      end case;
   end Enclosure_Value;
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
            return
              ((C (0.3387) * Sqrt (Re)) * Cbrt (Pr))
              / Sqrt (Sqrt (One + W * W));

         when others       =>
            W := Cbrt (Pr / C (0.0207));
            return
              ((C (0.886) * Sqrt (Re)) * Sqrt (Pr))
              / Sqrt (Sqrt (One + W * W));
      end case;
   end Plate_Value;
   function Enclosure_Range (Id : Model; A, B, D : Real) return String;
   function Enclosure_Range (Id : Model; A, B, D : Real) return String is
      function Within (V : Real; Lo, Hi : Long_Float) return Boolean
      is (V >= C (Lo) and then V <= C (Hi));
   begin
      case Id is
         when Ho     =>
            return (if A <= C (1.0E5) then "" else "ra");

         when Gd     =>
            return (if Within (A, 3.0E5, 7.0E9) then "" else "ra");

         when Ca     =>
            if not ((B / (C (0.2) + B)) * A >= C (1.0E3))
              or else not (A <= C (1.0E10))
            then
               return "ra";
            elsif not Within (B, 1.0E-3, 1.0E5) then
               return "pr";
            end if;
            return (if Within (D, 1.0, 10.0) then "" else "h_over_l");

         when Me     =>
            if not Within (A, 1.0E4, 1.0E7) then
               return "ra";
            elsif not Within (B, 1.0, 2.0E4) then
               return "pr";
            end if;
            return (if Within (D, 10.0, 40.0) then "" else "h_over_l");

         when others =>
            return "";
      end case;
   end Enclosure_Range;
   function Plate_Range (Id : Model; A, B, D : Real) return String;
   function Plate_Range (Id : Model; A, B, D : Real) return String is
      function Within (V : Real; Lo, Hi : Long_Float) return Boolean
      is (V >= C (Lo) and then V <= C (Hi));
   begin
      case Id is
         when Ll | La | Lq  =>
            if (if Id = Lq then A >= C (5.0E5) else not (A <= C (5.0E5))) then
               return "re";
            end if;
            return (if B >= C (0.6) then "" else "pr");

         when Tl | Tq | Mix =>
            if (if Id = Mix
                then not (A - D >= Zero and A <= C (1.0E8))
                else not Within (A, 5.0E5, 1.0E8))
            then
               return "re";
            elsif not Within (B, 0.6, 60.0) then
               return "pr";
            end if;
            return
              (if Id = Mix and then not Within (D, 1.0E5, 3.0E6)
               then "re_c"
               else "");

         when Co | Cq       =>
            if not (A <= C (5.0E5)) then
               return "re";
            end if;
            return (if A * B >= C (100.0) then "" else "pe");

         when others        =>
            return "";
      end case;
   end Plate_Range;
   function Evaluate (Id : Model; A, B, D : Real) return Estimate_Result is
      Enc   : constant Boolean := Id in Ho .. Me;
      Third : constant String :=
        (if Id in Ca | Me then "h_over_l" elsif Id = Mix then "re_c" else "");
      Nu    : Real;
   begin
      if not Is_Finite (A)
        or else (if Enc then not (A >= Zero) else not (A > Zero))
      then
         return
           Bad
             ((if Enc then "ra" else "re"),
              (if Enc then Nonnegative_Reason else Positive_Reason));
      elsif Id /= Ho and then (not Is_Finite (B) or else not (B > Zero)) then
         return Bad ("pr", Positive_Reason);
      elsif Third /= "" and then (not Is_Finite (D) or else not (D > Zero))
      then
         return Bad (Third, Positive_Reason);
      end if;
      Nu :=
        (if Enc
         then Enclosure_Value (Id, A, B, D)
         else Plate_Value (Id, A, B, D));
      if not Is_Finite (Nu) or else not (Nu > Zero) then
         return
           (No_Value, 0, No_Value_Reason'Length, No_Result (No_Value_Reason));
      end if;
      declare
         Flag : constant String :=
           (if Enc
            then Enclosure_Range (Id, A, B, D)
            else Plate_Range (Id, A, B, D));
      begin
         return (Success, Flag'Length, 0, (Flag'Length, Nu, Flag));
      end;
   end Evaluate;
   function Factor (R : Real; P, Q : Long_Float) return Scalar_Result is
      Name   : constant String := "xi_over_x";
      Less   : constant String := "must be less than 1";
      Reason : constant String := "factor is not finite and greater than zero";
      V      : Real;
   begin
      if not Is_Finite (R) or else not (R >= Zero) then
         return
           (Invalid_Input,
            Name'Length,
            Nonnegative_Reason'Length,
            Invalid (Name, Nonnegative_Reason));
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
end Ricemath_Ht_Conv.Plate_Enclosure_Core;
