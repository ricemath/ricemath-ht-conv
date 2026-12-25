with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Horizontal_Plate;
with Ricemath_Ht_Conv.Internal_Laminar;

--  Tests of the Hausen and lower-hot horizontal plate Measured forms: the rows of
--  tests/data/uncertain_reference.tsv (value, gradient, std_dev with a
--  relative input std_dev of 1 %), read from the file, never typed here.

procedure Uncertain_Entry_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package Hp is new Ricemath_Ht_Conv.Horizontal_Plate (Double);
   package Il is new Ricemath_Ht_Conv.Internal_Laminar (Double);
   subtype Real is Long_Float;
   use Il.U;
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
         if Name = "hausen_nusselt" then
            declare
               Xs    : constant String := Field (Line, 2);
               Gs    : constant String := Field (Line, 4);
               Value : constant Real := Real'Value (Field (Line, 3));
               Re    : constant Real := Item (Xs, 1);
               Pr    : constant Real := Item (Xs, 2);
               Dl    : constant Real := Item (Xs, 3);
               R     : constant Result :=
                 Il.Hausen_Nusselt
                   (Measure (Re, 0.01 * Re),
                    Measure (Pr, 0.01 * Pr),
                    Measure (Dl, 0.01 * Dl));
               P     : constant Double.Estimate_Result :=
                 Il.Hausen_Nusselt (Re, Pr, Dl);
               Sum   : constant Real :=
                 (R.Gradient (1) * 0.01 * Re)**2
                 + (R.Gradient (2) * 0.01 * Pr)**2
                 + (R.Gradient (3) * 0.01 * Dl)**2;
            begin
               Assert (R.Kind = Success, Name & " succeeds");
               Assert (R.Value = P.Value.Value, Name & " bits");
               Assert (Near (R.Value, Value), Name & " value");
               Assert (Near (R.Gradient (1), Item (Gs, 1)), Name & " g1");
               Assert (Near (R.Gradient (2), Item (Gs, 2)), Name & " g2");
               Assert (Near (R.Gradient (3), Item (Gs, 3)), Name & " g3");
               Assert (Near (R.Std_Dev, Sqrt (Sum)), Name & " sd");
               Rows := Rows + 1;
            end;
         elsif Name = "horizontal_plate_lower_hot_nusselt" then
            declare
               Ra    : constant Real := Item (Field (Line, 2), 1);
               Value : constant Real := Real'Value (Field (Line, 3));
               Grad  : constant Real := Item (Field (Line, 4), 1);
               R     : constant Hp.U.Result :=
                 Hp.Horizontal_Plate_Lower_Hot_Nusselt
                   (Hp.U.Measure (Ra, 0.01 * Ra));
            begin
               Assert (R.Kind = Success, Name & " succeeds");
               Assert (Near (R.Value, Value), Name & " value");
               Assert (Near (R.Gradient (1), Grad), Name & " g1");
               Assert (Near (R.Std_Dev, abs (Grad) * 0.01 * Ra), Name & " sd");
               Rows := Rows + 1;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 4, "entry and plate rows");
   --  An invalid input keeps the plain error.
   Assert
     (Il.Hausen_Nusselt
        (Measure (-1.0, 0.1), Measure (1.0, 0.1), Measure (0.1, 0.01)).Kind
      = Invalid_Input,
      "hausen invalid input");
end Uncertain_Entry_Tests;
