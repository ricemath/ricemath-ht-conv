with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Uncertain is
   package Ops is new Float_Ops (Real_Type);

   function Image (Item : Result) return String is
   begin
      case Item.Kind is
         when Success =>
            return Item.Note;

         when others  =>
            return Display (Item.Fault);
      end case;
   end Image;

   function Fail (Plain : Estimate_Result) return Result is
   begin
      case Plain.Kind is
         when Success       =>
            --  Not an error: the caller must not call Fail with a success.
            declare
               Reason : constant String := "the plain call succeeded";
            begin
               return
                 (Invalid_Input,
                  8,
                  Reason'Length,
                  0,
                  0,
                  Invalid ("estimate", Reason));
            end;

         when Invalid_Input =>
            return
              (Invalid_Input,
               Plain.Name_Length,
               Plain.Reason_Length,
               0,
               0,
               Plain.Fault);

         when No_Value      =>
            return
              (No_Value,
               Plain.Name_Length,
               Plain.Reason_Length,
               0,
               0,
               Plain.Fault);

         when Out_Of_Range  =>
            return
              (Out_Of_Range,
               Plain.Name_Length,
               Plain.Reason_Length,
               0,
               0,
               Plain.Fault);
      end case;
   end Fail;

   function Has_Std_Dev_Fault (Sd : Real_Array) return Boolean is
   begin
      for S of Sd loop
         if not Ops.Is_Finite (S) or else S < Zero then
            return True;
         end if;
      end loop;
      return False;
   end Has_Std_Dev_Fault;

   function Std_Dev_Fault (Sd : Real_Array) return Result is
      pragma Unreferenced (Sd);
      Reason : constant String := "must be finite and at least 0";
   begin
      return
        (Invalid_Input, 7, Reason'Length, 0, 0, Invalid ("std_dev", Reason));
   end Std_Dev_Fault;

   function Bad_Corr (N : Natural) return Result is
      pragma Unreferenced (N);
      Reason : constant String :=
        "must be symmetric, with unit diagonal and entries in [-1, 1]";
   begin
      return (Invalid_Input, 4, Reason'Length, 0, 0, Invalid ("corr", Reason));
   end Bad_Corr;

   --  The i-th name of a comma list.
   function Name_At (Names : String; K : Positive) return String is
      First : Positive := Names'First;
      Count : Positive := 1;
   begin
      for I in Names'Range loop
         if Names (I) = ',' then
            if Count = K then
               return Names (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Names (First .. Names'Last);
   end Name_At;

   function Corr_Ok (C : Correlation; N : Positive) return Boolean is
      One_V : constant Real_Type := One;
   begin
      if C'Length = 0 then
         return True;
      elsif C'Length /= N * N then
         return False;
      end if;
      for I in 1 .. N loop
         if C (C'First + (I - 1) * N + I - 1) /= One_V then
            return False;
         end if;
         for J in 1 .. N loop
            declare
               R : constant Real_Type := C (C'First + (I - 1) * N + J - 1);
            begin
               if not (R >= -One_V and R <= One_V)
                 or else R /= C (C'First + (J - 1) * N + I - 1)
               then
                  return False;
               end if;
            end;
         end loop;
      end loop;
      return True;
   end Corr_Ok;

   function Combined_Spread
     (G : Real_Array; Sd : Real_Array; Corr : Correlation) return Result
   is
      N        : constant Positive := G'Length;
      Variance : Real_Type := Zero;
      Overflow : Boolean := False;
      Scale    : Real_Type := Zero;
      Scaled   : Real_Type := Zero;

      function Weight (I, J : Positive) return Real_Type
      is (if Corr'Length = 0
          then (if I = J then One else Zero)
          else Corr (Corr'First + (I - 1) * N + J - 1));
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Gi : constant Real_Type := G (G'First + I - 1);
               Gj : constant Real_Type := G (G'First + J - 1);
               Ui : constant Real_Type := Sd (Sd'First + I - 1);
               Uj : constant Real_Type := Sd (Sd'First + J - 1);
            begin
               Variance := Variance + (((Gi * Gj) * Ui) * Uj) * Weight (I, J);
               if not Ops.Is_Finite (Variance) then
                  Overflow := True;
               end if;
            end;
         end loop;
      end loop;
      if not Overflow then
         return
           (Success,
            0,
            0,
            0,
            N,
            Zero,
            (if Variance > Zero then Ops.Sqrt (Variance) else Zero),
            G,
            "");
      end if;
      for I in 1 .. N loop
         declare
            Magnitude : constant Real_Type :=
              abs G (G'First + I - 1) * Sd (Sd'First + I - 1);
         begin
            if not Ops.Is_Finite (Magnitude) then
               return
                 (No_Value,
                  0,
                  0,
                  0,
                  0,
                  No_Result ("uncertainty sum is not finite"));
            end if;
            if Magnitude > Scale then
               Scale := Magnitude;
            end if;
         end;
      end loop;
      if Scale = Zero then
         return (Success, 0, 0, 0, N, Zero, Zero, G, "");
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Ui : constant Real_Type :=
                 G (G'First + I - 1) * Sd (Sd'First + I - 1) / Scale;
               Uj : constant Real_Type :=
                 G (G'First + J - 1) * Sd (Sd'First + J - 1) / Scale;
            begin
               if Sd (Sd'First + I - 1) /= Zero
                 and then Sd (Sd'First + J - 1) /= Zero
                 and then Weight (I, J) /= Zero
               then
                  Scaled := Scaled + Ui * Uj * Weight (I, J);
               end if;
            end;
         end loop;
      end loop;
      if not Ops.Is_Finite (Scaled) then
         return
           (No_Value, 0, 0, 0, 0, No_Result ("uncertainty sum is not finite"));
      elsif Scaled > Zero then
         return (Success, 0, 0, 0, N, Zero, Scale * Ops.Sqrt (Scaled), G, "");
      else
         return (Success, 0, 0, 0, N, Zero, Zero, G, "");
      end if;
   end Combined_Spread;

   function Combine
     (Value : Real_Type;
      Names : String;
      Input : Real_Array;
      Sd    : Real_Array;
      Low   : Real_Array;
      High  : Real_Array;
      G     : Real_Array;
      Corr  : Correlation) return Result
   is
      N      : constant Positive := Input'Length;
      Spread : Real_Type := Zero;
      Note   : String (1 .. 512);
      Used   : Natural := 0;
      Prefix : constant String := "near_limit: ";

      procedure Add (Text : String);
      procedure Add (Text : String) is
      begin
         Note (Used + 1 .. Used + Text'Length) := Text;
         Used := Used + Text'Length;
      end Add;

      function Weight (I, J : Positive) return Real_Type
      is (if Corr'Length = 0
          then (if I = J then One else Zero)
          else Corr (Corr'First + (I - 1) * N + J - 1));
   begin
      if Has_Std_Dev_Fault (Sd) then
         return Std_Dev_Fault (Sd);
      elsif not Corr_Ok (Corr, N) then
         return Bad_Corr (N);
      end if;
      declare
         Combined : constant Result := Combined_Spread (G, Sd, Corr);
      begin
         if Combined.Kind /= Success then
            return Combined;
         end if;
         Spread := Combined.Std_Dev;
      end;
      for I in 1 .. N loop
         declare
            V  : constant Real_Type := Input (Input'First + I - 1);
            U2 : constant Real_Type := Two * Sd (Sd'First + I - 1);
         begin
            if V - U2 < Low (Low'First + I - 1)
              or else V + U2 > High (High'First + I - 1)
            then
               if Used = 0 then
                  Add (Prefix);
               else
                  Add (", ");
               end if;
               Add (Name_At (Names, I));
            end if;
         end;
      end loop;
      return (Success, 0, 0, Used, N, Value, Spread, G, Note (1 .. Used));
   end Combine;

   --  The larger-Std_Dev result of two forms at a seam.
   function Larger (A, B : Result) return Result is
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
     (Best : Result; Step : Real_Type; Seam : String) return Result
   is
      Why : constant String :=
        "jump within 2 standard deviations of the nominal point";
   begin
      if Best.Kind /= Success then
         return Best;
      end if;
      if Step > Ops.From_F64 (0.01) * Best.Std_Dev then
         return Fail ((No_Value, 0, Why'Length, No_Result (Why)));
      end if;
      declare
         Total : constant Real_Type := Best.Std_Dev + Step;
         F     : constant Real_Type :=
           (if Best.Std_Dev > Zero then Total / Best.Std_Dev else One);
         Note  : constant String :=
           (if Best.Note'Length = 0 then "near_limit: " & Seam else Best.Note);
         G     : Real_Array (1 .. Best.Count);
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
end Ricemath_Ht_Conv.Uncertain;
