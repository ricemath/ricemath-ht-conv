with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Tube_Bank is
   subtype Real is Real_Type;
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real);
   use Chk;
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;

   Aligned_Rows   : constant Row_Table :=
     [(1, 0.70),
      (2, 0.80),
      (3, 0.86),
      (4, 0.90),
      (5, 0.92),
      (7, 0.95),
      (10, 0.97),
      (13, 0.98),
      (16, 0.99),
      (20, 1.0)];
   Staggered_Rows : constant Row_Table :=
     [(1, 0.64),
      (2, 0.76),
      (3, 0.84),
      (4, 0.89),
      (5, 0.92),
      (7, 0.95),
      (10, 0.97),
      (13, 0.98),
      (16, 0.99),
      (20, 1.0)];

   function Invalid_Text (Name, Reason : String) return Estimate_Result
   is (Invalid_Input, Name'Length, Reason'Length, Invalid (Name, Reason));

   --  C and m by Re and layout, with strict upper bounds.
   procedure Coefficients
     (Layout     : Tube_Layout;
      Re         : Real;
      St_Over_Sl : Real;
      Coef       : out Real;
      Exponent   : out Long_Float);
   procedure Coefficients
     (Layout     : Tube_Layout;
      Re         : Real;
      St_Over_Sl : Real;
      Coef       : out Real;
      Exponent   : out Long_Float)
   is
      Is_Aligned : constant Boolean := Layout = Aligned;
   begin
      Exponent := 0.40;
      if Re < C (100.0) then
         Coef := C (if Is_Aligned then 0.80 else 0.90);
      elsif Re < C (1000.0) then
         Coef := C (0.51);
         Exponent := 0.50;
      elsif Re < C (2.0E5) then
         Exponent := (if Is_Aligned then 0.63 else 0.60);
         if Is_Aligned then
            Coef := C (0.27);
         elsif St_Over_Sl < C (2.0) then
            Coef := C (0.35) * Powf (St_Over_Sl, C (0.2));
         else
            Coef := C (0.40);
         end if;
      else
         Coef := C (if Is_Aligned then 0.021 else 0.022);
         Exponent := 0.84;
      end if;
   end Coefficients;

   function Zukauskas_Tube_Bank_Nusselt
     (Layout : Tube_Layout; Re, Pr, Pr_Wall, St_Over_Sl : Real_Type)
      return Estimate_Result
   is
      Coef     : Real;
      Exponent : Long_Float;
      Nu       : Real;
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      elsif Is_Bad (Pr_Wall, False) then
         return Bad ("pr_wall", False);
      elsif Is_Bad (St_Over_Sl, False) then
         return Bad ("st_over_sl", False);
      end if;
      Coefficients (Layout, Re, St_Over_Sl, Coef, Exponent);
      Nu :=
        ((Coef * Powf (Re, C (Exponent))) * Powf (Pr, C (0.36)))
        * Sqrt (Sqrt (Pr / Pr_Wall));
      return
        Finish
          (Nu,
           (if Outside (Re, 10.0, 2.0E6)
            then "re"
            elsif Outside (Pr, 0.7, 500.0)
            then "pr"
            elsif Layout = Aligned
              and then Outside (St_Over_Sl, 0.7, Long_Float'Last)
            then "st_over_sl"
            else ""));
   end Zukauskas_Tube_Bank_Nusselt;

   function Row_Factor (Rows : Natural; Table : Row_Table) return Real_Type is
   begin
      if Rows >= 20 then
         return One;
      end if;
      for I in Table'First .. Table'Last - 1 loop
         if Table (I).Rows <= Rows and then Rows < Table (I + 1).Rows then
            declare
               --  Divide before multiplying, as in Rust.
               Step  : constant Real :=
                 C (Long_Float (Rows - Table (I).Rows))
                 / C (Long_Float (Table (I + 1).Rows - Table (I).Rows));
               Start : constant Real := C (Table (I).Factor);
            begin
               return Start + (C (Table (I + 1).Factor) - Start) * Step;
            end;
         end if;
      end loop;
      return One;
   end Row_Factor;

   function Zukauskas_Row_Correction
     (Layout : Tube_Layout; Rows : Natural) return Estimate_Result is
   begin
      if Rows = 0 then
         return Invalid_Text ("rows", "must be at least 1");
      end if;
      return
        Finish
          (Row_Factor
             (Rows,
              (if Layout = Aligned then Aligned_Rows else Staggered_Rows)),
           "");
   end Zukauskas_Row_Correction;

   function Tube_Bank_Max_Velocity_Ratio
     (Layout : Tube_Layout; St_Over_D, Sl_Over_D : Real_Type)
      return Estimate_Result
   is
      Half_T, Diagonal, Transverse_Gap, Diagonal_Gap : Real;
   begin
      if not (Is_Finite (St_Over_D) and then St_Over_D > One) then
         return
           Invalid_Text ("st_over_d", "must be finite and greater than 1");
      elsif Is_Bad (Sl_Over_D, False) then
         return Bad ("sl_over_d", False);
      elsif Layout = Aligned then
         return Finish (St_Over_D / (St_Over_D - One), "");
      end if;
      Half_T := St_Over_D * C (0.5);
      Diagonal := Sqrt (Sl_Over_D * Sl_Over_D + Half_T * Half_T);
      if not (Diagonal > One) then
         return
           Invalid_Text
             ("sl_over_d",
              "the diagonal pitch must be greater than the tube diameter");
      end if;
      Transverse_Gap := St_Over_D - One;
      Diagonal_Gap := C (2.0) * (Diagonal - One);
      return
        Finish
          (St_Over_D
           / (if Diagonal_Gap < Transverse_Gap
              then Diagonal_Gap
              else Transverse_Gap),
           "");
   end Tube_Bank_Max_Velocity_Ratio;

   function Tube_Bank_Max_Velocity_Ratio
     (Layout               : Tube_Layout;
      St_Over_D, Sl_Over_D : U.Measured;
      Corr                 : U.Correlation := U.No_Correlation) return U.Result
   is
      Plain : constant Estimate_Result :=
        Tube_Bank_Max_Velocity_Ratio
          (Layout, St_Over_D.Value, Sl_Over_D.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         St    : constant Real := St_Over_D.Value;
         Sl    : constant Real := Sl_Over_D.Value;
         Gap   : constant Real := St - One;
         By_T  : constant U.Real_Array := [-One / (Gap * Gap), Zero];
         Names : constant String := "st_over_d,longitudinal_pitch";
         Sd    : constant U.Real_Array :=
           [St_Over_D.Std_Dev, Sl_Over_D.Std_Dev];
         Low   : constant U.Real_Array := [One, -Max];
         High  : constant U.Real_Array := [Max, Max];
         Inp   : constant U.Real_Array := [St, Sl];
      begin
         if Layout = Aligned then
            return
              U.Combine
                (Plain.Value.Value, Names, Inp, Sd, Low, High, By_T, Corr);
         end if;
         declare
            D    : constant Real := Sqrt (Sl * Sl + (St * Half) * (St * Half));
            Gd   : constant Real := Two * (D - One);
            By_D : constant U.Real_Array :=
              [One / Gd - St * (St / (Two * D)) / (Gd * Gd),
               -St * (Two * Sl / D) / (Gd * Gd)];
            Own  : constant U.Real_Array := (if Gd < Gap then By_D else By_T);
            Oth  : constant U.Real_Array := (if Gd < Gap then By_T else By_D);
            Gg   : constant U.Real_Array :=
              [St / (Two * D) - One, Two * Sl / D];
            R1   : constant U.Result :=
              U.Combine
                (Plain.Value.Value, Names, Inp, Sd, Low, High, Own, Corr);
            R2   : constant U.Result :=
              U.Combine
                (Plain.Value.Value, Names, Inp, Sd, Low, High, Oth, Corr);
            Var  : Real := Zero;
         begin
            if R1.Kind /= Success then
               return R1;
            end if;
            for I in 1 .. 2 loop
               for J in 1 .. 2 loop
                  Var :=
                    Var
                    + Gg (I)
                      * Gg (J)
                      * Sd (I)
                      * Sd (J)
                      * (if Corr'Length = 0
                         then (if I = J then One else Zero)
                         else Corr (Corr'First + (I - 1) * 2 + J - 1));
               end loop;
            end loop;
            if abs (Gd - Gap)
              <= Two * (if Var > Zero then Sqrt (Var) else Zero)
            then
               declare
                  Note : constant String :=
                    (if R1.Note'Length = 0
                     then "near_limit: longitudinal_pitch"
                     else R1.Note & ", longitudinal_pitch");
               begin
                  return
                    (Success,
                     0,
                     0,
                     Note'Length,
                     2,
                     R1.Value,
                     (if R2.Std_Dev > R1.Std_Dev
                      then R2.Std_Dev
                      else R1.Std_Dev),
                     R1.Gradient,
                     Note);
               end;
            end if;
            return R1;
         end;
      end;
   end Tube_Bank_Max_Velocity_Ratio;

   function Zukauskas_Tube_Bank_Nusselt
     (Layout                      : Tube_Layout;
      Re, Pr, Pr_Wall, St_Over_Sl : U.Measured;
      Corr                        : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain      : constant Estimate_Result :=
        Zukauskas_Tube_Bank_Nusselt
          (Layout, Re.Value, Pr.Value, Pr_Wall.Value, St_Over_Sl.Value);
      Is_Aligned : constant Boolean := Layout = Aligned;

      function Region_Of (X : Real) return Natural
      is (if X < C (100.0)
          then 0
          elsif X < C (1000.0)
          then 1
          elsif X < C (2.0E5)
          then 2
          else 3);

      function Branch_Value
        (R, P, W, S : Real; Region : Natural; Low : Boolean) return Real;
      function Branch_Value
        (R, P, W, S : Real; Region : Natural; Low : Boolean) return Real
      is
         Coef : Real;
         Expo : Long_Float;
      begin
         case Region is
            when 0      =>
               Coef := C (if Is_Aligned then 0.80 else 0.90);
               Expo := 0.40;

            when 1      =>
               Coef := C (0.51);
               Expo := 0.50;

            when 2      =>
               Expo := (if Is_Aligned then 0.63 else 0.60);
               if Is_Aligned then
                  Coef := C (0.27);
               elsif Low then
                  Coef := C (0.35) * Powf (S, C (0.2));
               else
                  Coef := C (0.40);
               end if;

            when others =>
               Coef := C (if Is_Aligned then 0.021 else 0.022);
               Expo := 0.84;
         end case;
         return
           ((Coef * Powf (R, C (Expo))) * Powf (P, C (0.36)))
           * Sqrt (Sqrt (P / W));
      end Branch_Value;

      function Exponent_Of (Region : Natural) return Long_Float
      is (case Region is
            when 0      => 0.40,
            when 1      => 0.50,
            when 2      => (if Is_Aligned then 0.63 else 0.60),
            when others => 0.84);

      function Form (Region : Natural; Low : Boolean) return U.Result;
      function Form (Region : Natural; Low : Boolean) return U.Result is
         Nu          : constant Real :=
           Branch_Value
             (Re.Value,
              Pr.Value,
              Pr_Wall.Value,
              St_Over_Sl.Value,
              Region,
              Low);
         Sensitivity : constant Real :=
           (if Region = 2 and then not Is_Aligned and then Low
            then C (0.2) * Nu / St_Over_Sl.Value
            else Zero);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr,pr_wall,st_over_sl",
              [Re.Value, Pr.Value, Pr_Wall.Value, St_Over_Sl.Value],
              [Re.Std_Dev, Pr.Std_Dev, Pr_Wall.Std_Dev, St_Over_Sl.Std_Dev],
              [C (10.0),
               C (0.7),
               -C (Long_Float'Last),
               (if Is_Aligned then C (0.7) else -C (Long_Float'Last))],
              [C (2.0E6), C (500.0), C (Long_Float'Last), C (Long_Float'Last)],
              [C (Exponent_Of (Region)) * Nu / Re.Value,
               C (0.61) * Nu / Pr.Value,
               -C (0.25) * Nu / Pr_Wall.Value,
               Sensitivity],
              Corr);
      end Form;

      function Near (X, At_X, Sd : Real) return Boolean
      is (Sd > Zero and then abs (X - At_X) <= Two * Sd);

      Own_Low  : constant Boolean := St_Over_Sl.Value < C (2.0);
      On       : array (0 .. 3) of Boolean := [others => False];
      Step     : Real := Zero;
      Seam     : String (1 .. 11) := [others => ' '];
      Seam_Len : Natural := 0;
      Seam_At  : constant array (0 .. 2) of Long_Float :=
        [100.0, 1000.0, 2.0E5];
      St_Near  : Boolean := False;
      Best     : U.Result :=
        (if Plain.Kind /= Success
         then U.Fail (Plain)
         else Form (Region_Of (Re.Value), Own_Low));
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      On (Region_Of (Re.Value)) := True;
      for K in Seam_At'Range loop
         if Near (Re.Value, C (Seam_At (K)), Re.Std_Dev) then
            On (K) := True;
            On (K + 1) := True;
            Step :=
              Real'Max
                (Step,
                 abs (Branch_Value
                        (C (Seam_At (K)),
                         Pr.Value,
                         Pr_Wall.Value,
                         St_Over_Sl.Value,
                         K,
                         Own_Low)
                      - Branch_Value
                          (C (Seam_At (K)),
                           Pr.Value,
                           Pr_Wall.Value,
                           St_Over_Sl.Value,
                           K + 1,
                           Own_Low)));
            Seam (1 .. 2) := "re";
            Seam_Len := 2;
         end if;
      end loop;
      St_Near :=
        not Is_Aligned
        and then On (2)
        and then Near (St_Over_Sl.Value, C (2.0), St_Over_Sl.Std_Dev);
      if St_Near then
         Step :=
           Real'Max
             (Step,
              abs (Branch_Value
                     (Re.Value, Pr.Value, Pr_Wall.Value, C (2.0), 2, True)
                   - Branch_Value
                       (Re.Value,
                        Pr.Value,
                        Pr_Wall.Value,
                        C (2.0),
                        2,
                        False)));
         if Seam_Len = 0 then
            Seam := "st_over_sl ";
            Seam_Len := 10;
         end if;
      end if;
      declare
         First : Boolean := True;
      begin
         for R in On'Range loop
            if On (R) then
               for Low in Boolean loop
                  if (St_Near and then R = 2) or else Low = Own_Low then
                     if First then
                        Best := Form (R, Low);
                        First := False;
                     else
                        Best := U.Larger (Best, Form (R, Low));
                     end if;
                  end if;
               end loop;
            end if;
         end loop;
      end;
      if Seam_Len > 0 then
         return U.Across_Seam (Best, Step, Seam (1 .. Seam_Len));
      end if;
      return Best;
   end Zukauskas_Tube_Bank_Nusselt;
end Ricemath_Ht_Conv.Tube_Bank;
