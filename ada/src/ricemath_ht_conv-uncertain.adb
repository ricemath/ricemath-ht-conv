with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Uncertain is
   package Ops is new Float_Ops (Real_Type);

   function Image (Item : Result) return String is
   begin
      case Item.Kind is
         when Success =>
            return Item.Note;

         when others =>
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
        (Invalid_Input,
         7,
         Reason'Length,
         0,
         0,
         Invalid ("std_dev", Reason));
   end Std_Dev_Fault;

   function Bad_Corr (N : Natural) return Result is
      pragma Unreferenced (N);
      Reason : constant String :=
        "must be symmetric, with unit diagonal and entries in [-1, 1]";
   begin
      return
        (Invalid_Input, 4, Reason'Length, 0, 0, Invalid ("corr", Reason));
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
      N        : constant Positive := Input'Length;
      Variance : Real_Type := Zero;
      Note     : String (1 .. 512);
      Used     : Natural := 0;
      Prefix   : constant String := "near_limit: ";

      procedure Add (Text : String);
      procedure Add (Text : String) is
      begin
         Note (Used + 1 .. Used + Text'Length) := Text;
         Used := Used + Text'Length;
      end Add;

      function Weight (I, J : Positive) return Real_Type
      is (if Corr'Length = 0 then (if I = J then One else Zero)
          else Corr (Corr'First + (I - 1) * N + J - 1));
   begin
      if Has_Std_Dev_Fault (Sd) then
         return Std_Dev_Fault (Sd);
      elsif not Corr_Ok (Corr, N) then
         return Bad_Corr (N);
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               Gi : constant Real_Type := G (G'First + I - 1);
               Gj : constant Real_Type := G (G'First + J - 1);
               Ui : constant Real_Type := Sd (Sd'First + I - 1);
               Uj : constant Real_Type := Sd (Sd'First + J - 1);
            begin
               if Ui /= Zero and then Uj /= Zero then
                  Variance :=
                    Variance + (((Gi * Gj) * Ui) * Uj) * Weight (I, J);
               end if;
            end;
         end loop;
      end loop;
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
      return
        (Success,
         0,
         0,
         Used,
         N,
         Value,
         (if Variance > Zero then Ops.Sqrt (Variance) else Zero),
         G,
         Note (1 .. Used));
   end Combine;
end Ricemath_Ht_Conv.Uncertain;
