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
      return Finish (T * T, (if Outside (Ra, 0.0, 1.0E12) then "ra" else ""));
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
      return Finish (T * T, (if Outside (Ra, 0.0, 1.0E12) then "ra" else ""));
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

   function Mixed_Convection_Nusselt
     (Nu_Forced, Nu_Natural, Exponent : Real_Type; Assisting : Boolean)
      return Estimate_Result
   is
      Ratio     : Real;
      Power     : Real;
      Log_Base  : Real;
      Value     : Real;
   begin
      if Is_Bad (Nu_Forced, True) then
         return Bad ("nu_forced", True);
      elsif Is_Bad (Nu_Natural, True) then
         return Bad ("nu_natural", True);
      elsif Is_Bad (Exponent, False) then
         return Bad ("exponent", False);
      end if;
      if Nu_Forced = Zero then
         return
           Finish
             (Nu_Natural,
              (if Outside (Exponent, 3.0, 4.0) then "exponent" else ""));
      end if;
      Ratio := Nu_Natural / Nu_Forced;
      Power := Exp (Exponent * Ln (Ratio));
      if not Assisting and then Power >= One then
         return Finish (Zero, "");
      end if;
      Log_Base := (if Assisting then Ln_1P (Power) else Ln_1P (-Power));
      Value := Nu_Forced * Exp (Log_Base / Exponent);
      return
        Finish
          (Value,
           (if Outside (Exponent, 3.0, 4.0) then "exponent" else ""));
   end Mixed_Convection_Nusselt;

   function Richardson_Number (Gr, Re : Real_Type) return Estimate_Result
   is
      Ri : Real;
   begin
      if Is_Bad (Gr, True) then
         return Bad ("gr", True);
      elsif Is_Bad (Re, False) then
         return Bad ("re", False);
      end if;
      Ri := Gr / (Re * Re);
      return Finish (Ri, (if Outside (Ri, 0.1, 10.0) then "ri" else ""));
   end Richardson_Number;

   function Popiel_Churchill_Vertical_Cylinder_Nusselt
     (Ra, Pr, L_Over_D : Real_Type) return Estimate_Result
   is
      Fp_Result : constant Estimate_Result :=
        Churchill_Chu_Vertical_Plate_Nusselt (Ra, Pr);
      Gr : Real;
      B  : Real;
      Cc : Real;
      Nu : Real;
   begin
      if Is_Bad (Ra, False) then
         return Bad ("ra", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      elsif Is_Bad (L_Over_D, False) then
         return Bad ("l_over_d", False);
      end if;
      if Fp_Result.Kind /= Success then
         return Fp_Result;
      end if;
      Gr := Ra / Pr;
      B := C (0.0571322) + C (0.20305) * Powf (Pr, C (-0.43));
      Cc :=
        C (0.9165)
        - C (0.0043) * Sqrt (Pr)
        + C (0.01333) * Ln (Pr)
        + C (0.0004809) / Pr;
      Nu :=
        Fp_Result.Value.Value
        * (One
           + B
             * Powf
                 (Sqrt (C (32.0)) * Powf (Gr, C (-0.25)) * L_Over_D, Cc));
      return
        Finish
          (Nu,
           (if Outside (Ra, 0.0, 1.0E12)
            then "ra"
            elsif Outside (Pr, 0.01, 100.0)
            then "pr"
            else ""));
   end Popiel_Churchill_Vertical_Cylinder_Nusselt;

   function Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result
   is
      P, Q, Hi, Lo, S : Real;
   begin
      if Is_Bad (Ra, False) then
         return Bad ("ra", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      end if;
      P :=
        C (0.518)
        * Powf (Ra, C (0.25))
        * Powf (One + Powf (C (0.559) / Pr, C (0.6)), C (-5.0 / 12.0));
      Q := C (0.1) * Cbrt (Ra);
      if P > Q then
         Hi := P;
         Lo := Q;
      else
         Hi := Q;
         Lo := P;
      end if;
      S := Hi * Powf (One + Powf (Lo / Hi, C (15.0)), C (1.0 / 15.0));
      return Finish (C (2.0) / Ln_1P (C (2.0) / S), "");
   end Kuehn_Goldstein_Horizontal_Cylinder_Nusselt;

   Top : constant Long_Float := Long_Float'Last;

   --  Nu = T0 + K Ra^P / psi(A, E), or its square when Square. Hi_Ra is the
   --  upper limit of Ra and Lo_Pr the lower limit of Pr.
   function Measured_Form
     (Plain          : Estimate_Result;
      Ra, Pr         : U.Measured;
      Corr           : U.Correlation;
      T0, K, A, E, P : Long_Float;
      Square         : Boolean;
      Hi_Ra          : Long_Float;
      Lo_Pr          : Long_Float) return U.Result;

   function Measured_Form
     (Plain          : Estimate_Result;
      Ra, Pr         : U.Measured;
      Corr           : U.Correlation;
      T0, K, A, E, P : Long_Float;
      Square         : Boolean;
      Hi_Ra          : Long_Float;
      Lo_Pr          : Long_Float) return U.Result is
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R    : constant Real := Ra.Value;
         Q    : constant Real := Pr.Value;
         Uu   : constant Real := Ops.Powf (C (A) / Q, C (0.5625));
         Z    : constant Real :=
           C (K) * Ops.Powf (R, C (P)) / Ops.Powf (One + Uu, C (E));
         Mul  : constant Real :=
           (if Square then C (2.0) * (C (T0) + Z) * Z else Z);
         D_Ra : constant Real := Mul * C (P) / R;
         D_Pr : constant Real :=
           Mul * C (E) * C (0.5625) * Uu / (Q * (One + Uu));
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "ra,pr",
              [R, Q],
              [Ra.Std_Dev, Pr.Std_Dev],
              [-C (Top), C (Lo_Pr)],
              [C (Hi_Ra), C (Top)],
              [D_Ra, D_Pr],
              Corr);
      end;
   end Measured_Form;

   function Churchill_Chu_Vertical_Plate_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Measured_Form
         (Churchill_Chu_Vertical_Plate_Nusselt (Ra.Value, Pr.Value),
          Ra,
          Pr,
          Corr,
          0.825,
          0.387,
          0.492,
          8.0 / 27.0,
          1.0 / 6.0,
          True,
          1.0E12,
          -Top));
   function Churchill_Chu_Vertical_Plate_Laminar_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Measured_Form
         (Churchill_Chu_Vertical_Plate_Laminar_Nusselt (Ra.Value, Pr.Value),
          Ra,
          Pr,
          Corr,
          0.68,
          0.670,
          0.492,
          4.0 / 9.0,
          0.25,
          False,
          1.0E9,
          -Top));
   function Churchill_Chu_Horizontal_Cylinder_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Measured_Form
         (Churchill_Chu_Horizontal_Cylinder_Nusselt (Ra.Value, Pr.Value),
          Ra,
          Pr,
          Corr,
          0.60,
          0.387,
          0.559,
          8.0 / 27.0,
          1.0 / 6.0,
          True,
          1.0E12,
          -Top));
   function Churchill_Sphere_Natural_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Measured_Form
         (Churchill_Sphere_Natural_Nusselt (Ra.Value, Pr.Value),
          Ra,
          Pr,
          Corr,
          2.0,
          0.589,
          0.469,
          4.0 / 9.0,
          0.25,
          False,
          1.0E11,
          0.7));
   function Mixed_Convection_Nusselt
     (Nu_Forced, Nu_Natural, Exponent : U.Measured;
      Assisting : Boolean;
      Corr      : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Mixed_Convection_Nusselt
          (Nu_Forced.Value, Nu_Natural.Value, Exponent.Value, Assisting);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Nf : constant Real := Nu_Forced.Value;
         Nn : constant Real := Nu_Natural.Value;
         N  : constant Real := Exponent.Value;
         S  : constant Real := (if Assisting then One else -One);
         V  : constant Real := Plain.Value.Value;
         G_F, G_N, G_E : Real;
      begin
         if Nf = Zero then
            --  Plain value is Nu_n here: only the Nu_n gradient is non-zero.
            G_F := Zero;
            G_N := One;
            G_E := Zero;
         else
            declare
               P    : constant Real :=
                 (if Nn = Zero then Zero else Exp (N * Ln (Nn / Nf)));
               L    : constant Real := Ln_1P (S * P);
               Opp  : constant Real := One + S * P;
               Ln_R : constant Real :=
                 (if Nn = Zero then Zero else Ln (Nn / Nf));
            begin
               G_F := V / (Nf * Opp);
               G_N :=
                 (if Nn = Zero then Zero
                  else V * S * P / (Nn * Opp));
               G_E := V * ((S * P * Ln_R) / (N * Opp) - L / (N * N));
            end;
         end if;
         return
           U.Combine
             (V,
              "nu_forced,nu_natural,exponent",
              [Nf, Nn, N],
              [Nu_Forced.Std_Dev, Nu_Natural.Std_Dev, Exponent.Std_Dev],
              [C (0.0), C (0.0), -C (Top)],
              [C (Top), C (Top), C (Top)],
              [G_F, G_N, G_E],
              Corr);
      end;
   end Mixed_Convection_Nusselt;

   function Richardson_Number
     (Gr, Re : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Richardson_Number (Gr.Value, Re.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         G  : constant Real := Gr.Value;
         R  : constant Real := Re.Value;
         D2 : constant Real := R * R;
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "gr,re",
              [G, R],
              [Gr.Std_Dev, Re.Std_Dev],
              [C (0.0), C (0.0)],
              [C (Top), C (Top)],
              [One / D2, C (-2.0) * G / (D2 * R)],
              Corr);
      end;
   end Richardson_Number;

   --  Relative step for the central differences of the uncertain forms.
   function Step (X : Real) return Real is
     (C (1.0E-6) * (if X = Zero then One else abs X));

   --  Central difference of a plain result in one input; zero when either
   --  side is not a success.
   function Central
     (Plus, Minus : Estimate_Result; H : Real) return Real is
     (if Plus.Kind = Success and then Minus.Kind = Success
      then (Plus.Value.Value - Minus.Value.Value) / (C (2.0) * H)
      else Zero);

   function Popiel_Churchill_Vertical_Cylinder_Nusselt
     (Ra, Pr, L_Over_D : U.Measured;
      Corr             : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Popiel_Churchill_Vertical_Cylinder_Nusselt
          (Ra.Value, Pr.Value, L_Over_D.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R  : constant Real := Ra.Value;
         Q  : constant Real := Pr.Value;
         L  : constant Real := L_Over_D.Value;
         Hr : constant Real := Step (R);
         Hq : constant Real := Step (Q);
         Hl : constant Real := Step (L);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "ra,pr,l_over_d",
              [R, Q, L],
              [Ra.Std_Dev, Pr.Std_Dev, L_Over_D.Std_Dev],
              [C (0.0), C (0.0), C (0.0)],
              [C (Top), C (Top), C (Top)],
              [Central
                 (Popiel_Churchill_Vertical_Cylinder_Nusselt
                    (R + Hr, Q, L),
                  Popiel_Churchill_Vertical_Cylinder_Nusselt
                    (R - Hr, Q, L),
                  Hr),
               Central
                 (Popiel_Churchill_Vertical_Cylinder_Nusselt
                    (R, Q + Hq, L),
                  Popiel_Churchill_Vertical_Cylinder_Nusselt
                    (R, Q - Hq, L),
                  Hq),
               Central
                 (Popiel_Churchill_Vertical_Cylinder_Nusselt
                    (R, Q, L + Hl),
                  Popiel_Churchill_Vertical_Cylinder_Nusselt
                    (R, Q, L - Hl),
                  Hl)],
              Corr);
      end;
   end Popiel_Churchill_Vertical_Cylinder_Nusselt;

   function Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (Ra.Value, Pr.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R  : constant Real := Ra.Value;
         Q  : constant Real := Pr.Value;
         Hr : constant Real := Step (R);
         Hq : constant Real := Step (Q);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "ra,pr",
              [R, Q],
              [Ra.Std_Dev, Pr.Std_Dev],
              [C (0.0), C (0.0)],
              [C (Top), C (Top)],
              [Central
                 (Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (R + Hr, Q),
                  Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (R - Hr, Q),
                  Hr),
               Central
                 (Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (R, Q + Hq),
                  Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (R, Q - Hq),
                  Hq)],
              Corr);
      end;
   end Kuehn_Goldstein_Horizontal_Cylinder_Nusselt;

end Ricemath_Ht_Conv.Natural_External;
