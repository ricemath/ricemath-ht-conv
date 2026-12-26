with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;
with Ricemath_Ht_Conv.Fin_Math;

package body Ricemath_Ht_Conv.Fin is
   package Check is new Checks (Numbers);
   package Ops is new Float_Ops (Real_Type);
   use Check;
   use Ops;

   function Fault (Name, Reason : String) return Estimate_Result;
   function Fault (Name, Reason : String) return Estimate_Result is
   begin
      return
        (Invalid_Input, Name'Length, Reason'Length, Invalid (Name, Reason));
   end Fault;

   function Nonnegative (Value : Real_Type) return Estimate_Result;
   function Nonnegative (Value : Real_Type) return Estimate_Result is
      Reason : constant String := "the result is not finite and nonnegative";
   begin
      if Is_Finite (Value) and then Value >= Zero then
         return (Success, 0, 0, (0, Value, ""));
      end if;
      return (No_Value, 0, Reason'Length, No_Result (Reason));
   end Nonnegative;

   function Efficiency (Ml, Tip_Parameter : Real_Type) return Estimate_Result;
   function Efficiency (Ml, Tip_Parameter : Real_Type) return Estimate_Result
   is
      E, T, Value : Real_Type;
   begin
      if Is_Bad (Ml, True) then
         return Bad ("ml", True);
      elsif Is_Bad (Tip_Parameter, True) then
         return Bad ("tip_parameter", True);
      elsif Ml = Zero then
         return Finish (One, "");
      end if;
      E := Exp_M1 (-(Two * Ml));
      T := -E / (Two + E);
      if Tip_Parameter = Zero then
         Value := T / Ml;
      elsif Tip_Parameter >= Ml then
         Value :=
           ((One + T / Tip_Parameter) / (One + Ml / Tip_Parameter))
           / (One + Tip_Parameter * T);
      else
         Value :=
           ((T / Ml + Tip_Parameter / Ml) / (One + Tip_Parameter / Ml))
           / (One + Tip_Parameter * T);
      end if;
      return Finish (Value, "");
   end Efficiency;

   function Straight_Fin_Efficiency_Adiabatic_Tip
     (Ml : Real_Type) return Estimate_Result
   is (Efficiency (Ml, Zero));
   function Straight_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : Real_Type) return Estimate_Result
   is (Efficiency (Ml, Tip_Parameter));
   function Pin_Fin_Efficiency_Adiabatic_Tip
     (Ml : Real_Type) return Estimate_Result
   is (Efficiency (Ml, Zero));
   function Pin_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : Real_Type) return Estimate_Result
   is (Efficiency (Ml, Tip_Parameter));

   function Corrected_Fin_Length
     (Length, Area_Over_Perimeter : Real_Type) return Estimate_Result is
   begin
      if Is_Bad (Length, True) then
         return Bad ("length", True);
      elsif Is_Bad (Area_Over_Perimeter, True) then
         return Bad ("area_over_perimeter", True);
      end if;
      return Nonnegative (Length + Area_Over_Perimeter);
   end Corrected_Fin_Length;

   function Overall_Surface_Efficiency
     (Fin_Efficiency, Fin_Area, Total_Area : Real_Type) return Estimate_Result
   is
   begin
      if Is_Bad (Fin_Efficiency, True) then
         return Bad ("fin_efficiency", True);
      elsif Fin_Efficiency > One then
         return Fault ("fin_efficiency", "must be at most 1");
      elsif Is_Bad (Fin_Area, True) then
         return Bad ("fin_area", True);
      elsif Is_Finite (Total_Area)
        and then Total_Area > Zero
        and then Fin_Area > Total_Area
      then
         return Fault ("fin_area", "must not exceed total_area");
      elsif Is_Bad (Total_Area, False) then
         return Bad ("total_area", False);
      end if;
      return
        Nonnegative
          ((Total_Area - Fin_Area)
           / Total_Area
           + (Fin_Area / Total_Area) * Fin_Efficiency);
   end Overall_Surface_Efficiency;

   function Annular_Fin_Efficiency_Adiabatic_Tip
     (Inner_Mr, Outer_Mr : Real_Type) return Estimate_Result
   is (Annular_Fin_Efficiency_Convective_Tip (Inner_Mr, Outer_Mr, Zero));

   function Annular_Fin_Efficiency_Convective_Tip
     (Inner_Mr, Outer_Mr, Tip_Parameter : Real_Type) return Estimate_Result is
   begin
      if Is_Bad (Inner_Mr, False) then
         return Bad ("inner_mr", False);
      elsif Is_Bad (Outer_Mr, False) then
         return Bad ("outer_mr", False);
      elsif Outer_Mr < Inner_Mr then
         return Fault ("outer_mr", "must be at least inner_mr");
      elsif Is_Bad (Tip_Parameter, True) then
         return Bad ("tip_parameter", True);
      elsif Inner_Mr = Outer_Mr then
         return Finish (One, "");
      end if;
      return
        Finish
          (From_F64
             (Fin_Math.Annular
                (To_F64 (Inner_Mr),
                 To_F64 (Outer_Mr),
                 To_F64 (Tip_Parameter))),
           "");
   end Annular_Fin_Efficiency_Convective_Tip;

   --  Numbers with an uncertainty. The value is the plain value; the
   --  gradient is the closed form of the correlation above.
   function Corrected_Fin_Length
     (Length, Area_Over_Perimeter : U.Measured;
      Corr                        : U.Correlation := U.No_Correlation)
      return U.Result
   is
      P : constant Estimate_Result :=
        Corrected_Fin_Length (Length.Value, Area_Over_Perimeter.Value);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      return
        U.Combine
          (P.Value.Value,
           "length,area_over_perimeter",
           [Length.Value, Area_Over_Perimeter.Value],
           [Length.Std_Dev, Area_Over_Perimeter.Std_Dev],
           [-Max, -Max],
           [Max, Max],
           [One, One],
           Corr);
   end Corrected_Fin_Length;

   function Overall_Surface_Efficiency
     (Fin_Efficiency, Fin_Area, Total_Area : U.Measured;
      Corr                                 : U.Correlation := U.No_Correlation)
      return U.Result
   is
      P : constant Estimate_Result :=
        Overall_Surface_Efficiency
          (Fin_Efficiency.Value, Fin_Area.Value, Total_Area.Value);
   begin
      if P.Kind /= Success then
         return U.Fail (P);
      end if;
      declare
         E : constant Real_Type := Fin_Efficiency.Value;
         A : constant Real_Type := Fin_Area.Value;
         T : constant Real_Type := Total_Area.Value;
      begin
         return
           U.Combine
             (P.Value.Value,
              "fin_efficiency,fin_area,total_area",
              [E, A, T],
              [Fin_Efficiency.Std_Dev, Fin_Area.Std_Dev, Total_Area.Std_Dev],
              [-Max, -Max, -Max],
              [Max, Max, Max],
              [A / T, (E - One) / T, (A - A * E) / (T * T)],
              Corr);
      end;
   end Overall_Surface_Efficiency;

   --  The gradient (d eta / d ml, d eta / d tip) of Efficiency, from
   --  eta = (t + h) / ((ml + h) (1 + h t)), t = tanh (ml), h = tip.
   function Efficiency_Gradient (Ml, Tip : Real_Type) return U.Real_Array;
   function Efficiency_Gradient (Ml, Tip : Real_Type) return U.Real_Array is
   begin
      if Ml = Zero then
         return [-Tip, Zero];
      end if;
      declare
         E  : constant Real_Type := Exp_M1 (-(Two * Ml));
         T  : constant Real_Type := -E / (Two + E);
         Dt : constant Real_Type := One - T * T;
         N  : constant Real_Type := T + Tip;
         A  : constant Real_Type := One + Tip * T;
         D  : constant Real_Type := (Ml + Tip) * A;
         Dm : constant Real_Type := A + (Ml + Tip) * Tip * Dt;
         Dh : constant Real_Type := A + (Ml + Tip) * T;
      begin
         return [(Dt * D - N * Dm) / (D * D), (D - N * Dh) / (D * D)];
      end;
   end Efficiency_Gradient;

   function Efficiency_U
     (Ml, Tip : U.Measured; Plain : Estimate_Result; Corr : U.Correlation)
      return U.Result;
   function Efficiency_U
     (Ml, Tip : U.Measured; Plain : Estimate_Result; Corr : U.Correlation)
      return U.Result is
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         G : constant U.Real_Array :=
           Efficiency_Gradient (Ml.Value, Tip.Value);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "ml,tip_parameter",
              [Ml.Value, Tip.Value],
              [Ml.Std_Dev, Tip.Std_Dev],
              [-Max, -Max],
              [Max, Max],
              G,
              Corr);
      end;
   end Efficiency_U;

   function Adiabatic_U
     (Ml : U.Measured; Plain : Estimate_Result) return U.Result;
   function Adiabatic_U
     (Ml : U.Measured; Plain : Estimate_Result) return U.Result is
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      return
        U.Combine
          (Plain.Value.Value,
           "ml",
           [Ml.Value],
           [Ml.Std_Dev],
           [-Max],
           [Max],
           [Efficiency_Gradient (Ml.Value, Zero) (1)],
           U.No_Correlation);
   end Adiabatic_U;

   function Straight_Fin_Efficiency_Adiabatic_Tip
     (Ml : U.Measured) return U.Result
   is (Adiabatic_U (Ml, Straight_Fin_Efficiency_Adiabatic_Tip (Ml.Value)));

   function Straight_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Efficiency_U
         (Ml,
          Tip_Parameter,
          Straight_Fin_Efficiency_Convective_Tip
            (Ml.Value, Tip_Parameter.Value),
          Corr));

   function Pin_Fin_Efficiency_Adiabatic_Tip (Ml : U.Measured) return U.Result
   is (Adiabatic_U (Ml, Pin_Fin_Efficiency_Adiabatic_Tip (Ml.Value)));

   function Pin_Fin_Efficiency_Convective_Tip
     (Ml, Tip_Parameter : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Efficiency_U
         (Ml,
          Tip_Parameter,
          Pin_Fin_Efficiency_Convective_Tip (Ml.Value, Tip_Parameter.Value),
          Corr));

   function Equal_Radii_U
     (Inner, Outer, Tip : U.Measured;
      Three             : Boolean;
      Corr              : U.Correlation;
      Plain             : Estimate_Result) return U.Result;
   function Equal_Radii_U
     (Inner, Outer, Tip : U.Measured;
      Three             : Boolean;
      Corr              : U.Correlation;
      Plain             : Estimate_Result) return U.Result
   is
      Why : constant String := "the slope at equal radii is not calculated";
   begin
      if Inner.Std_Dev > Zero
        or else Outer.Std_Dev > Zero
        or else (Three and then Tip.Std_Dev > Zero)
      then
         return U.Fail ((No_Value, 0, Why'Length, No_Result (Why)));
      end if;
      return
        U.Combine
          (Plain.Value.Value,
           (if Three
            then "inner_mr,outer_mr,tip_parameter"
            else "inner_mr,outer_mr"),
           (if Three
            then [Inner.Value, Outer.Value, Tip.Value]
            else [Inner.Value, Outer.Value]),
           (if Three then [Zero, Zero, Zero] else [Zero, Zero]),
           (if Three then [-Max, -Max, -Max] else [-Max, -Max]),
           (if Three then [Max, Max, Max] else [Max, Max]),
           (if Three then [Zero, Zero, Zero] else [Zero, Zero]),
           Corr);
   end Equal_Radii_U;

   function Annular_U
     (Inner, Outer, Tip : U.Measured;
      Three             : Boolean;
      Corr              : U.Correlation;
      Plain             : Estimate_Result) return U.Result;
   function Annular_U
     (Inner, Outer, Tip : U.Measured;
      Three             : Boolean;
      Corr              : U.Correlation;
      Plain             : Estimate_Result) return U.Result
   is
      Xi  : constant Long_Float := To_F64 (Inner.Value);
      Xo  : constant Long_Float := To_F64 (Outer.Value);
      B   : constant Long_Float := (if Three then To_F64 (Tip.Value) else 0.0);
      Gap : constant Long_Float := Xo - Xi;
      Thr : constant Long_Float := (if Xo < 1.0 then 0.01 * Xo else 0.01);

      function Form (Short : Boolean) return U.Result;
      function Form (Short : Boolean) return U.Result is
         V : Long_Float;
         G : Fin_Math.Slope;
      begin
         Fin_Math.Annular_Slope (Xi, Xo, B, Short, V, G);
         declare
            Names : constant String :=
              (if Three
               then "inner_mr,outer_mr,tip_parameter"
               else "inner_mr,outer_mr");
         begin
            return
              U.Combine
                (Plain.Value.Value,
                 Names,
                 (if Three
                  then [Inner.Value, Outer.Value, Tip.Value]
                  else [Inner.Value, Outer.Value]),
                 (if Three
                  then [Inner.Std_Dev, Outer.Std_Dev, Tip.Std_Dev]
                  else [Inner.Std_Dev, Outer.Std_Dev]),
                 (if Three then [-Max, -Max, -Max] else [-Max, -Max]),
                 (if Three then [Max, Max, Max] else [Max, Max]),
                 (if Three
                  then [From_F64 (G (1)), From_F64 (G (2)), From_F64 (G (3))]
                  else [From_F64 (G (1)), From_F64 (G (2))]),
                 Corr);
         end;
      end Form;

      function Step return Real_Type;
      function Step return Real_Type is
         Vs, Vl : Long_Float;
         Gs, Gl : Fin_Math.Slope;
      begin
         Fin_Math.Annular_Slope (Xi, Xo, B, True, Vs, Gs);
         Fin_Math.Annular_Slope (Xi, Xo, B, False, Vl, Gl);
         return From_F64 (abs (Vs - Vl));
      end Step;

      R12 : constant Real_Type :=
        (if Corr'Length = 0 then Zero else Corr (Corr'First + 1));
      Si  : constant Real_Type := Inner.Std_Dev;
      So  : constant Real_Type := Outer.Std_Dev;
      K   : constant Real_Type := (if Xo < 1.0 then From_F64 (0.99) else One);
      Var : constant Real_Type :=
        K * K * So * So + Si * Si - Two * K * Si * So * R12;
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      if Gap = 0.0 then
         return Equal_Radii_U (Inner, Outer, Tip, Three, Corr, Plain);
      end if;
      if (Si > Zero or else So > Zero)
        and then Var > Zero
        and then abs (Gap - Thr) <= 2.0 * To_F64 (Sqrt (Var))
      then
         return
           U.Across_Seam
             (U.Larger (Form (Gap < Thr), Form (Gap >= Thr)),
              Step,
              "outer_mr");
      end if;
      return Form (Gap < Thr);
   end Annular_U;

   function Annular_Fin_Efficiency_Adiabatic_Tip
     (Inner_Mr, Outer_Mr : U.Measured;
      Corr               : U.Correlation := U.No_Correlation) return U.Result
   is (Annular_U
         (Inner_Mr,
          Outer_Mr,
          U.Exact (Zero),
          False,
          Corr,
          Annular_Fin_Efficiency_Adiabatic_Tip
            (Inner_Mr.Value, Outer_Mr.Value)));

   function Annular_Fin_Efficiency_Convective_Tip
     (Inner_Mr, Outer_Mr, Tip_Parameter : U.Measured;
      Corr                              : U.Correlation := U.No_Correlation)
      return U.Result
   is (Annular_U
         (Inner_Mr,
          Outer_Mr,
          Tip_Parameter,
          True,
          Corr,
          Annular_Fin_Efficiency_Convective_Tip
            (Inner_Mr.Value, Outer_Mr.Value, Tip_Parameter.Value)));
end Ricemath_Ht_Conv.Fin;
