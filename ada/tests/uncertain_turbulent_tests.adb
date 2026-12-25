with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Internal_Turbulent;

--  Tests of the Measured overloads of Internal_Turbulent: the reference table
--  (value bits, gradient), a correlated case, the near_limit note and the
--  plain errors, as in tests/uncertain_part3.rs.

procedure Uncertain_Turbulent_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package It is new Ricemath_Ht_Conv.Internal_Turbulent (Double);
   subtype Real is Long_Float;
   use It.U;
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

   function Call (Name : String; X : Real_Array) return Result;
   function Call (Name : String; X : Real_Array) return Result is
      function M (I : Positive) return Measured
      is (Measure (X (I), 0.01 * X (I)));
   begin
      if Name = "dittus_boelter_nusselt:to_fluid" then
         return It.Dittus_Boelter_Nusselt (M (1), M (2), To_Fluid);
      elsif Name = "dittus_boelter_nusselt:from_fluid" then
         return It.Dittus_Boelter_Nusselt (M (1), M (2), From_Fluid);
      elsif Name = "gnielinski_nusselt" then
         return It.Gnielinski_Nusselt (M (1), M (2), M (3));
      elsif Name = "petukhov_friction_factor" then
         return It.Petukhov_Friction_Factor (M (1));
      elsif Name = "haaland_friction_factor" then
         return It.Haaland_Friction_Factor (M (1), M (2));
      else
         return It.Swamee_Jain_Friction_Factor (M (1), M (2));
      end if;
   end Call;

   function Plain (Name : String; X : Real_Array) return Real;
   function Plain (Name : String; X : Real_Array) return Real is
      R : constant Double.Estimate_Result :=
        (if Name = "dittus_boelter_nusselt:to_fluid"
         then It.Dittus_Boelter_Nusselt (X (1), X (2), To_Fluid)
         elsif Name = "dittus_boelter_nusselt:from_fluid"
         then It.Dittus_Boelter_Nusselt (X (1), X (2), From_Fluid)
         elsif Name = "gnielinski_nusselt"
         then It.Gnielinski_Nusselt (X (1), X (2), X (3))
         elsif Name = "petukhov_friction_factor"
         then It.Petukhov_Friction_Factor (X (1))
         elsif Name = "haaland_friction_factor"
         then It.Haaland_Friction_Factor (X (1), X (2))
         else It.Swamee_Jain_Friction_Factor (X (1), X (2)));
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
         if Name
            in "dittus_boelter_nusselt:to_fluid"
             | "dittus_boelter_nusselt:from_fluid"
             | "gnielinski_nusselt"
             | "petukhov_friction_factor"
             | "haaland_friction_factor"
             | "swamee_jain_friction_factor"
         then
            declare
               Xs : constant String := Field (Line, 2);
               Gs : constant String := Field (Line, 4);
               N  : constant Natural := 1 + Ada.Strings.Fixed.Count (Xs, ",");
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
                     Assert
                       (Near (R.Gradient (I), Item (Gs, I)),
                        Name & " gradient" & I'Image);
                     Sum := Sum + (R.Gradient (I) * 0.01 * X (I))**2;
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

   --  Full correlation: variance (g1 u1 + g2 u2)^2 for r = 1.
   declare
      A  : constant Result :=
        It.Haaland_Friction_Factor
          (Measure (1.0E5, 1.0E3), Measure (0.001, 1.0E-4));
      B  : constant Result :=
        It.Haaland_Friction_Factor
          (Measure (1.0E5, 1.0E3),
           Measure (0.001, 1.0E-4),
           [1.0, 1.0, 1.0, 1.0]);
      Sd : constant Real :=
        abs (A.Gradient (1) * 1.0E3 + A.Gradient (2) * 1.0E-4);
   begin
      Assert (Near (B.Std_Dev, Sd), "correlated variance");
   end;

   --  Near the limit, and the plain errors that stay errors.
   declare
      P  : constant Result :=
        It.Petukhov_Friction_Factor (Measure (3030.0, 20.0));
      D  : constant Result :=
        It.Dittus_Boelter_Nusselt
          (Measure (1.01E4, 100.0), Measure (4.0, 0.1), From_Fluid);
      G  : constant Result :=
        It.Gnielinski_Nusselt
          (Measure (1.0E5, 1.0E3), Measure (4.0, 0.1), Exact (0.02));
      E  : constant Result :=
        It.Gnielinski_Nusselt
          (Measure (900.0, 1.0), Measure (4.0, 0.1), Measure (0.03, 0.001));
      Ng : constant Result :=
        It.Petukhov_Friction_Factor (Measure (1.0E5, -1.0));
   begin
      Assert (Image (P) = "near_limit: re", "petukhov note");
      Assert (Image (D) = "near_limit: re", "dittus note");
      Assert (G.Kind = Success and then Image (G) = "", "no note");
      Assert (E.Kind /= Success, "plain error stays");
      Assert
        (Ng.Kind = Invalid_Input and then Ng.Fault.Name = "std_dev",
         "negative std_dev");
   end;
end Uncertain_Turbulent_Tests;
