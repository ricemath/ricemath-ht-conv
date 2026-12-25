with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Annulus;

--  Tests of more Measured forms: the rows of tests/data/uncertain_reference.tsv
--  (value, gradient, std_dev with a relative input std_dev of 1 %), read from
--  the file, never typed here. Each row is found by its name in Call.

procedure Uncertain_More_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package An is new Ricemath_Ht_Conv.Annulus (Double);
   subtype Real is Long_Float;
   use An.U;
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

   --  Number of inputs of a function of this file; 0 when it is not here.
   function Inputs (Name : String) return Natural
   is (if Name = "concentric_cylinders_conductivity_ratio"
         or Name = "concentric_spheres_conductivity_ratio"
       then 3
       else 0);

   function Call (Name : String; M : Real_Array) return Result;
   function Call (Name : String; M : Real_Array) return Result is
      function Ms (K : Positive) return Measured
      is (Measure (M (2 * K - 1), M (2 * K)));
   begin
      if Name = "concentric_cylinders_conductivity_ratio" then
         return An.Concentric_Cylinders_Conductivity_Ratio (Ms (1), Ms (2), Ms (3));
      else
         return An.Concentric_Spheres_Conductivity_Ratio (Ms (1), Ms (2), Ms (3));
      end if;
   end Call;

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
         N    : constant Natural := Inputs (Name);
      begin
         if N > 0 then
            declare
               Xs    : constant String := Field (Line, 2);
               Gs    : constant String := Field (Line, 4);
               Value : constant Real := Real'Value (Field (Line, 3));
               M     : Real_Array (1 .. 2 * N);
               Sum   : Real := 0.0;
            begin
               for K in 1 .. N loop
                  M (2 * K - 1) := Item (Xs, K);
                  M (2 * K) := 0.01 * Item (Xs, K);
               end loop;
               declare
                  R : constant Result := Call (Name, M);
               begin
                  Assert (R.Kind = Success, Name & " succeeds");
                  Assert (Near (R.Value, Value), Name & " value");
                  for K in 1 .. N loop
                     Assert
                       (Near (R.Gradient (K), Item (Gs, K)),
                        Name & " gradient" & Integer'Image (K));
                     Sum := Sum + (R.Gradient (K) * M (2 * K)) ** 2;
                  end loop;
                  Assert (Near (R.Std_Dev, Sqrt (Sum)), Name & " sd");
               end;
               Rows := Rows + 1;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 4, "rows of this file");
   --  An invalid input keeps the plain error.
   Assert
     (An.Concentric_Cylinders_Conductivity_Ratio
        (Measure (1.0E5, 1.0), Measure (0.7, 0.01), Measure (-2.0, 0.1)).Kind
      = Invalid_Input,
      "annulus invalid input");
end Uncertain_More_Tests;
