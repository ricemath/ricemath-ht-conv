with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Cylinder_Sphere;

--  Tests of the Whitaker, Fand and Perkins-Leppert Measured forms: the rows of
--  tests/data/uncertain_reference.tsv (value, gradient, std_dev with a
--  relative input std_dev of 1 %), read from the file, never typed here.

procedure Uncertain_Cylinder_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package Cs is new Ricemath_Ht_Conv.Cylinder_Sphere (Double);
   subtype Real is Long_Float;
   use Cs.U;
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
         if Name = "whitaker_sphere_nusselt"
           or Name = "churchill_bernstein_cylinder_nusselt"
           or Name = "sanitjai_goldstein_cylinder_nusselt"
           or Name = "fand_cylinder_nusselt"
           or Name = "perkins_leppert_cylinder_nusselt"
         then
            declare
               Xs    : constant String := Field (Line, 2);
               Gs    : constant String := Field (Line, 4);
               Value : constant Real := Real'Value (Field (Line, 3));
               Re    : constant Real := Item (Xs, 1);
               Pr    : constant Real := Item (Xs, 2);
               N     : constant Positive :=
                 (if Name = "whitaker_sphere_nusselt"
                    or Name = "perkins_leppert_cylinder_nusselt"
                  then 3
                  else 2);
               Vr    : constant Real := (if N = 3 then Item (Xs, 3) else 1.0);
               A     : constant Measured := Measure (Re, 0.01 * Re);
               B     : constant Measured := Measure (Pr, 0.01 * Pr);
               V     : constant Measured := Measure (Vr, 0.01 * Vr);
               R     : constant Result :=
                 (if Name = "whitaker_sphere_nusselt"
                  then Cs.Whitaker_Sphere_Nusselt (A, B, V)
                  elsif Name = "fand_cylinder_nusselt"
                  then Cs.Fand_Cylinder_Nusselt (A, B)
                  elsif Name = "churchill_bernstein_cylinder_nusselt"
                  then Cs.Churchill_Bernstein_Cylinder_Nusselt (A, B)
                  elsif Name = "sanitjai_goldstein_cylinder_nusselt"
                  then Cs.Sanitjai_Goldstein_Cylinder_Nusselt (A, B)
                  else Cs.Perkins_Leppert_Cylinder_Nusselt (A, B, V));
               P     : constant Double.Estimate_Result :=
                 (if Name = "whitaker_sphere_nusselt"
                  then Cs.Whitaker_Sphere_Nusselt (Re, Pr, Vr)
                  elsif Name = "fand_cylinder_nusselt"
                  then Cs.Fand_Cylinder_Nusselt (Re, Pr)
                  elsif Name = "churchill_bernstein_cylinder_nusselt"
                  then Cs.Churchill_Bernstein_Cylinder_Nusselt (Re, Pr)
                  elsif Name = "sanitjai_goldstein_cylinder_nusselt"
                  then Cs.Sanitjai_Goldstein_Cylinder_Nusselt (Re, Pr)
                  else Cs.Perkins_Leppert_Cylinder_Nusselt (Re, Pr, Vr));
               Sum   : Real :=
                 (R.Gradient (1) * 0.01 * Re)
                 **2
                 + (R.Gradient (2) * 0.01 * Pr)**2;
            begin
               Assert (R.Kind = Success, Name & " succeeds");
               Assert (R.Value = P.Value.Value, Name & " bits");
               Assert (Near (R.Value, Value), Name & " value");
               Assert (Near (R.Gradient (1), Item (Gs, 1)), Name & " g1");
               Assert (Near (R.Gradient (2), Item (Gs, 2)), Name & " g2");
               if N = 3 then
                  Sum := Sum + (R.Gradient (3) * 0.01 * Vr)**2;
                  Assert (Near (R.Gradient (3), Item (Gs, 3)), Name & " g3");
               end if;
               Assert (Near (R.Std_Dev, Sqrt (Sum)), Name & " sd");
               Rows := Rows + 1;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 10, "cylinder and sphere rows");
   --  An invalid input keeps the plain error.
   Assert
     (Cs.Fand_Cylinder_Nusselt (Measure (-1.0, 0.1), Measure (1.0, 0.1)).Kind
      = Invalid_Input,
      "fand invalid input");
end Uncertain_Cylinder_Tests;
