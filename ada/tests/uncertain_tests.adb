with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Internal_Classic;

--  Tests of the Measured overloads of Internal_Classic: the reference table
--  (value bits, gradient), the variance with a correlation, exact inputs,
--  errors of Std_Dev and the near_limit note.

procedure Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   use type Ricemath_Ht_Conv.Status_Kind;
   package Ic is new Ricemath_Ht_Conv.Internal_Classic (Double);
   subtype Real is Long_Float;
   use Ic.U;
   use Ada.Numerics.Long_Elementary_Functions;
   Path : constant String := "tests/data/uncertain_reference.tsv";

   function Field (Line : String; N : Positive) return String;
   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Line (First .. Line'Last);
   end Field;

   function Item (List : String; N : Positive) return Real;
   function Item (List : String; N : Positive) return Real is
      First : Positive := List'First;
      Count : Positive := 1;
   begin
      for I in List'Range loop
         if List (I) = ',' then
            if Count = N then
               return Real'Value (List (First .. I - 1));
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Real'Value (List (First .. List'Last));
   end Item;

   function Near (A, B : Real) return Boolean
   is (abs (A - B) <= 1.0E-9 * abs (B) + 1.0E-300);

   --  The overload and the plain call for one row; the arity is the number
   --  of inputs.
   function Call (Name : String; X : Real_Array) return Result;
   function Call (Name : String; X : Real_Array) return Result is
      function M (I : Positive) return Measured
      is (Measure (X (I), 0.01 * X (I)));
   begin
      if Name = "sieder_tate_turbulent_nusselt" then
         return Ic.Sieder_Tate_Turbulent_Nusselt (M (1), M (2), M (3));
      elsif Name = "colburn_nusselt" then
         return Ic.Colburn_Nusselt (M (1), M (2));
      elsif Name = "petukhov_nusselt" then
         return Ic.Petukhov_Nusselt (M (1), M (2), M (3));
      elsif Name = "seban_shimazaki_nusselt" then
         return Ic.Seban_Shimazaki_Nusselt (M (1));
      elsif Name = "skupinski_nusselt" then
         return Ic.Skupinski_Nusselt (M (1));
      else
         return Ic.Lyon_Nusselt (M (1));
      end if;
   end Call;

   function Plain (Name : String; X : Real_Array) return Real;
   function Plain (Name : String; X : Real_Array) return Real is
      R : constant Double.Estimate_Result :=
        (if Name = "sieder_tate_turbulent_nusselt"
         then Ic.Sieder_Tate_Turbulent_Nusselt (X (1), X (2), X (3))
         elsif Name = "colburn_nusselt"
         then Ic.Colburn_Nusselt (X (1), X (2))
         elsif Name = "petukhov_nusselt"
         then Ic.Petukhov_Nusselt (X (1), X (2), X (3))
         elsif Name = "seban_shimazaki_nusselt"
         then Ic.Seban_Shimazaki_Nusselt (X (1))
         elsif Name = "skupinski_nusselt"
         then Ic.Skupinski_Nusselt (X (1))
         else Ic.Lyon_Nusselt (X (1)));
   begin
      return R.Value.Value;
   end Plain;

   File : Ada.Text_IO.File_Type;
   Rows : Natural := 0;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
   declare
      Header : constant String := Ada.Text_IO.Get_Line (File);
   begin
      Assert (Header'Length > 0, "reference header");
   end;
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
         Name : constant String := Field (Line, 1);
      begin
         if Name in "sieder_tate_turbulent_nusselt"
                  | "colburn_nusselt"
                  | "petukhov_nusselt"
                  | "seban_shimazaki_nusselt"
                  | "skupinski_nusselt"
                  | "lyon_nusselt"
         then
            declare
               Xs : constant String := Field (Line, 2);
               Gs : constant String := Field (Line, 4);
               N  : constant Natural :=
                 1 + Ada.Strings.Fixed.Count (Xs, ",");
               X  : Real_Array (1 .. N);
            begin
               for I in X'Range loop
                  X (I) := Item (Xs, I);
               end loop;
               declare
                  R     : constant Result := Call (Name, X);
                  Sum   : Real := 0.0;
                  Value : constant Real := Real'Value (Field (Line, 3));
               begin
                  Assert (R.Kind = Success, Name & " succeeds");
                  Assert (R.Value = Plain (Name, X), Name & " bits");
                  Assert (Near (R.Value, Value), Name & " value");
                  for I in X'Range loop
                     Assert (Near (R.Gradient (I), Item (Gs, I)),
                             Name & " gradient" & I'Image);
                     Sum := Sum + (R.Gradient (I) * 0.01 * X (I)) ** 2;
                  end loop;
                  Assert (Near (R.Std_Dev, Sqrt (Sum)), Name & " sd");
                  Rows := Rows + 1;
               end;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 12, "twelve reference rows");

   --  Exact inputs: zero Std_Dev, and no note inside the range.
   declare
      R : constant Result :=
        Ic.Colburn_Nusselt (Exact (1.0E5), Exact (0.7));
   begin
      Assert (R.Kind = Success and then R.Std_Dev = 0.0, "exact inputs");
      Assert (Image (R) = "", "no note");
   end;

   --  Full correlation: variance (g1 u1 + g2 u2)^2 for r = 1.
   declare
      A : constant Result :=
        Ic.Colburn_Nusselt (Measure (1.0E5, 1.0E3), Measure (7.0, 0.1));
      B : constant Result :=
        Ic.Colburn_Nusselt
          (Measure (1.0E5, 1.0E3), Measure (7.0, 0.1), [1.0, 1.0, 1.0, 1.0]);
      Sd : constant Real :=
        abs (A.Gradient (1) * 1.0E3 + A.Gradient (2) * 0.1);
   begin
      Assert (Near (B.Std_Dev, Sd), "correlated variance");
      Assert (B.Std_Dev > A.Std_Dev, "correlation adds");
   end;

   --  Errors: Std_Dev, nominal value, correlation.
   declare
      Neg : constant Result := Ic.Lyon_Nusselt (Measure (1000.0, -1.0));
      Nan : constant Result :=
        Ic.Lyon_Nusselt (Measure (1000.0, Double.Nan));
      Bad : constant Result := Ic.Lyon_Nusselt (Measure (-1.0, 0.0));
      Cor : constant Result :=
        Ic.Colburn_Nusselt
          (Measure (1.0E5, 1.0), Measure (7.0, 0.1), [1.0, 0.5, 0.2, 1.0]);
   begin
      Assert (Neg.Kind = Invalid_Input and then Neg.Fault.Name = "std_dev",
              "negative std_dev");
      Assert (Nan.Kind = Invalid_Input and then Nan.Fault.Name = "std_dev",
              "nan std_dev");
      Assert (Bad.Kind = Invalid_Input and then Bad.Fault.Name = "pe",
              "invalid nominal");
      Assert (Cor.Kind = Invalid_Input and then Cor.Fault.Name = "corr",
              "asymmetric correlation");
   end;

   --  Near the limit: a success with a note for each affected input.
   declare
      Near_Pe : constant Result := Ic.Lyon_Nusselt (Measure (110.0, 6.0));
      Two_In  : constant Result :=
        Ic.Colburn_Nusselt (Measure (1.1E4, 600.0), Measure (0.75, 0.04));
   begin
      Assert (Near_Pe.Kind = Success, "near limit succeeds");
      Assert (Image (Near_Pe) = "near_limit: pe", "pe note");
      Assert (Image (Two_In) = "near_limit: re, pr", "two notes");
   end;
end Uncertain_Tests;
