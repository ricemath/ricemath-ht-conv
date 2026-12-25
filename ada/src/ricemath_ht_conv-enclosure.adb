with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Enclosure is
   package Ops is new Float_Ops (Real_Type);
   function C (V : Long_Float) return Real_Type renames Ops.From_F64;
   Top : constant Long_Float := Long_Float'Last;

   --  The larger-Std_Dev result of two forms at a seam.
   function Larger (A, B : U.Result) return U.Result;
   function Larger (A, B : U.Result) return U.Result is
   begin
      if A.Kind /= Success then
         return A;
      elsif B.Kind /= Success then
         return B;
      elsif B.Std_Dev > A.Std_Dev then
         return B;
      else
         return A;
      end if;
   end Larger;

   --  Add the step across a seam and the note to the larger form.
   function Across_Seam
     (Best : U.Result; Step : Real; Seam : String) return U.Result;
   function Across_Seam
     (Best : U.Result; Step : Real; Seam : String) return U.Result
   is
      Why : constant String :=
        "jump within 2 standard deviations of the nominal point";
   begin
      if Best.Kind /= Success then
         return Best;
      end if;
      if Step > C (0.01) * Best.Std_Dev then
         return U.Fail ((No_Value, 0, Why'Length, No_Result (Why)));
      end if;
      declare
         Total : constant Real := Best.Std_Dev + Step;
         F     : constant Real :=
           (if Best.Std_Dev > Zero then Total / Best.Std_Dev else One);
         Note  : constant String :=
           (if Best.Note'Length = 0 then "near_limit: " & Seam else Best.Note);
         G     : U.Real_Array (1 .. Best.Count);
      begin
         for K in G'Range loop
            G (K) :=
              Best.Gradient (K) * (if Best.Std_Dev > Zero then F else One);
         end loop;
         return
           (Success,
            0,
            0,
            Note'Length,
            Best.Count,
            Best.Value,
            (if Best.Std_Dev > Zero then Total else Best.Std_Dev),
            G,
            Note);
      end;
   end Across_Seam;

   function Hollands_Horizontal_Enclosure_Nusselt
     (Ra : U.Measured) return U.Result
   is
      Plain : constant Result :=
        Hollands_Horizontal_Enclosure_Nusselt (Ra.Value);

      function Form (On1, On2 : Boolean) return U.Result;
      function Form (On1, On2 : Boolean) return U.Result is
         X : constant Real := Ra.Value;
         G : constant Real :=
           (if On1 then C (1.44) * C (1708.0) / (X * X) else Zero)
           + (if On2 then Ops.Cbrt (X / C (5830.0)) / (C (3.0) * X) else Zero);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "ra",
              [X],
              [Ra.Std_Dev],
              [-C (Top)],
              [C (1.0E5)],
              [G],
              U.No_Correlation);
      end Form;

      On1  : constant Boolean := Ra.Value > C (1708.0);
      On2  : constant Boolean := Ops.Cbrt (Ra.Value / C (5830.0)) - One > Zero;
      Near1 : constant Boolean :=
        Ra.Std_Dev > Zero
        and then Ops.Abs_Of (Ra.Value - C (1708.0)) <= Two * Ra.Std_Dev;
      Near2 : constant Boolean :=
        Ra.Std_Dev > Zero
        and then Ops.Abs_Of (Ra.Value - C (5830.0)) <= Two * Ra.Std_Dev;
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         B0 : constant U.Result := Form (On1, On2);
         B1 : constant U.Result :=
           (if Near1 then Larger (B0, Form (not On1, On2)) else B0);
         B2 : constant U.Result :=
           (if Near2 then Larger (B1, Form (On1, not On2)) else B1);
         B3 : constant U.Result :=
           (if Near1 and then Near2
            then Larger (B2, Form (not On1, not On2))
            else B2);
      begin
         return
           (if Near1 or else Near2
            then Across_Seam (B3, Zero, "ra")
            else B3);
      end;
   end Hollands_Horizontal_Enclosure_Nusselt;

   function Catton_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Result :=
        Catton_Vertical_Enclosure_Nusselt (Ra.Value, Pr.Value, H_Over_L.Value);

      function Side_Value (H : Real; Side : Natural) return Real;
      function Side_Value (H : Real; Side : Natural) return Real is
         G : constant Real := (Pr.Value / (C (0.2) + Pr.Value)) * Ra.Value;
      begin
         if Side = 0 then
            return C (0.18) * Ops.Powf (G, C (0.29));
         else
            return
              (C (0.22) * Ops.Powf (G, C (0.28))) / Ops.Sqrt (Ops.Sqrt (H));
         end if;
      end Side_Value;

      function Form (Side : Natural) return U.Result;
      function Form (Side : Natural) return U.Result is
         Nu : constant Real := Side_Value (H_Over_L.Value, Side);
         E  : constant Real := (if Side = 0 then C (0.29) else C (0.28));
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "ra,pr,h_over_l",
              [Ra.Value, Pr.Value, H_Over_L.Value],
              [Ra.Std_Dev, Pr.Std_Dev, H_Over_L.Std_Dev],
              [C (1.0E3) * (C (0.2) + Pr.Value) / Pr.Value,
               C (1.0E-3),
               One],
              [C (1.0E10), C (1.0E5), C (10.0)],
              [E * Nu / Ra.Value,
               E * Nu * C (0.2) / (Pr.Value * (C (0.2) + Pr.Value)),
               (if Side = 0 then Zero else -(C (0.25) * Nu / H_Over_L.Value))],
              Corr);
      end Form;

      First : constant Natural := (if H_Over_L.Value >= Two then 1 else 0);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      if H_Over_L.Std_Dev > Zero
        and then Ops.Abs_Of (H_Over_L.Value - Two) <= Two * H_Over_L.Std_Dev
      then
         return
           Across_Seam
             (Larger (Form (First), Form (1 - First)),
              Ops.Abs_Of (Side_Value (Two, 1) - Side_Value (Two, 0)),
              "h_over_l");
      end if;
      return Form (First);
   end Catton_Vertical_Enclosure_Nusselt;

   function Globe_Dropkin_Horizontal_Enclosure_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Result :=
        Globe_Dropkin_Horizontal_Enclosure_Nusselt (Ra.Value, Pr.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Nu : constant Real := Plain.Value.Value;
      begin
         return
           U.Combine
             (Nu,
              "ra,pr",
              [Ra.Value, Pr.Value],
              [Ra.Std_Dev, Pr.Std_Dev],
              [C (3.0E5), -C (Top)],
              [C (7.0E9), C (Top)],
              [Nu / (C (3.0) * Ra.Value), C (0.074) * Nu / Pr.Value],
              Corr);
      end;
   end Globe_Dropkin_Horizontal_Enclosure_Nusselt;

   function Macgregor_Emery_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Result :=
        Macgregor_Emery_Vertical_Enclosure_Nusselt
          (Ra.Value, Pr.Value, H_Over_L.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Nu : constant Real := Plain.Value.Value;
      begin
         return
           U.Combine
             (Nu,
              "ra,pr,h_over_l",
              [Ra.Value, Pr.Value, H_Over_L.Value],
              [Ra.Std_Dev, Pr.Std_Dev, H_Over_L.Std_Dev],
              [C (1.0E4), One, C (10.0)],
              [C (1.0E7), C (2.0E4), C (40.0)],
              [C (0.25) * Nu / Ra.Value,
               C (0.012) * Nu / Pr.Value,
               -C (0.3) * Nu / H_Over_L.Value],
              Corr);
      end;
   end Macgregor_Emery_Vertical_Enclosure_Nusselt;
end Ricemath_Ht_Conv.Enclosure;
