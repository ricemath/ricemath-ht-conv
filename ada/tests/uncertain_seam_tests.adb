with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Cylinder_Sphere;
with Ricemath_Ht_Conv.Internal_Laminar;
with Ricemath_Ht_Conv.Natural_External;
with Ricemath_Ht_Conv.Tube_Bank;
with Ricemath_Ht_Conv.Uncertain;

--  Tests of the Measured forms of Zukauskas (cylinder and tube bank) and the
--  Shah entry mean Nusselt number: the rows of the reference file
--  (value, gradient, std_dev with a relative input std_dev of 1 %), read from
--  the file, never typed here. Rows far from a seam only. A row near a seam is
--  tested for the note or the No_Value result.

procedure Uncertain_Seam_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package Cs is new Ricemath_Ht_Conv.Cylinder_Sphere (Double);
   package Il is new Ricemath_Ht_Conv.Internal_Laminar (Double);
   package Tb is new Ricemath_Ht_Conv.Tube_Bank (Double);
   package Ne is new Ricemath_Ht_Conv.Natural_External (Double);
   subtype Real is Long_Float;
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

   function MC (V, S : Real) return Cs.U.Measured renames Cs.U.Measure;
   function MI (V, S : Real) return Il.U.Measured renames Il.U.Measure;
   function Rel_C (X : Real) return Cs.U.Measured
   is (Cs.U.Measure (X, 0.01 * X));
   function Rel_I (X : Real) return Il.U.Measured
   is (Il.U.Measure (X, 0.01 * X));
   function Rel_T (X : Real) return Tb.U.Measured
   is (Tb.U.Measure (X, 0.01 * X));

   generic
      with package P is new Ricemath_Ht_Conv.Uncertain (<>);
   procedure Check
     (Name : String; R : P.Result; Xs, Gs : String; Value : Real);
   procedure Check (Name : String; R : P.Result; Xs, Gs : String; Value : Real)
   is
      Sum : Real := 0.0;
   begin
      Assert (R.Kind = Success, Name & " succeeds");
      Assert (Near (Real (R.Value), Value), Name & " value");
      for K in 1 .. R.Count loop
         Assert
           (Near (Real (R.Gradient (K)), Item (Gs, K)), Name & " gradient");
         Sum := Sum + (Real (R.Gradient (K)) * 0.01 * Item (Xs, K))**2;
      end loop;
      Assert (Near (Real (R.Std_Dev), Sqrt (Sum)), Name & " sd");
   end Check;
   procedure Check_C is new Check (Cs.U);
   procedure Check_I is new Check (Il.U);
   procedure Check_T is new Check (Tb.U);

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
         Xs   : constant String := Field (Line, 2);
         Gs   : constant String := Field (Line, 4);
         V    : constant Real :=
           (if Name = "zukauskas_cylinder_nusselt"
              or Name = "shah_entry_mean_nusselt_t"
              or Name = "zukauskas_tube_bank_nusselt:aligned"
              or Name = "zukauskas_tube_bank_nusselt:staggered"
            then Real'Value (Field (Line, 3))
            else 0.0);
      begin
         if Name = "zukauskas_cylinder_nusselt" then
            Check_C
              (Name,
               Cs.Zukauskas_Cylinder_Nusselt
                 (Rel_C (Item (Xs, 1)),
                  Rel_C (Item (Xs, 2)),
                  Rel_C (Item (Xs, 3))),
               Xs,
               Gs,
               V);
            Rows := Rows + 1;
         elsif Name = "shah_entry_mean_nusselt_t" then
            Check_I
              (Name,
               Il.Shah_Entry_Mean_Nusselt_T
                 (Rel_I (Item (Xs, 1)),
                  Rel_I (Item (Xs, 2)),
                  Rel_I (Item (Xs, 3))),
               Xs,
               Gs,
               V);
            Rows := Rows + 1;
         elsif Name = "zukauskas_tube_bank_nusselt:aligned"
           or Name = "zukauskas_tube_bank_nusselt:staggered"
         then
            Check_T
              (Name,
               Tb.Zukauskas_Tube_Bank_Nusselt
                 ((if Name = "zukauskas_tube_bank_nusselt:aligned"
                   then Aligned
                   else Staggered),
                  Rel_T (Item (Xs, 1)),
                  Rel_T (Item (Xs, 2)),
                  Rel_T (Item (Xs, 3)),
                  Rel_T (Item (Xs, 4))),
               Xs,
               Gs,
               V);
            Rows := Rows + 1;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 11, "zukauskas and shah rows");

   --  Invalid input keeps the plain error.
   Assert
     (Cs.Zukauskas_Cylinder_Nusselt
        (MC (-1.0, 0.1), MC (1.0, 0.1), MC (1.0, 0.1))
        .Kind
      = Invalid_Input,
      "zukauskas cylinder invalid input");
   Assert
     (Il.Shah_Entry_Mean_Nusselt_T
        (MI (1000.0, 1.0), MI (-7.0, 0.1), MI (0.1, 0.01))
        .Kind
      = Invalid_Input,
      "shah invalid input");
   Assert
     (Tb.Zukauskas_Tube_Bank_Nusselt
        (Aligned,
         Tb.U.Measure (1.0E4, 1.0),
         Tb.U.Measure (0.7, 0.01),
         Tb.U.Measure (0.7, 0.01),
         Tb.U.Measure (0.0, 0.01))
        .Kind
      = Invalid_Input,
      "tube bank invalid input");

   --  On a seam the jump is larger than 1 % of the std_dev: No_Value.
   Assert
     (Cs.Zukauskas_Cylinder_Nusselt
        (MC (40.0, 0.5), MC (1.0, 0.0), MC (1.0, 0.0))
        .Kind
      = No_Value,
      "zukauskas cylinder on a seam");
   Assert
     (Tb.Zukauskas_Tube_Bank_Nusselt
        (Aligned,
         Tb.U.Measure (1000.0, 5.0),
         Tb.U.Measure (1.0, 0.0),
         Tb.U.Measure (1.0, 0.0),
         Tb.U.Measure (1.0, 0.0))
        .Kind
      = No_Value,
      "tube bank on a seam");

   --  Natural convection forms with uncertainty: an exact input gives the
   --  plain value; one invalid input gives Invalid_Input. The full set is
   --  replayed in natural_replay_check.adb; these lines name each function
   --  for the gate.
   declare
      Rich   : constant Ne.U.Result :=
        Ne.Richardson_Number (Ne.U.Exact (4.0), Ne.U.Exact (2.0));
      Mixed  : constant Ne.U.Result :=
        Ne.Mixed_Convection_Nusselt
          (Ne.U.Exact (10.0), Ne.U.Exact (20.0), Ne.U.Exact (3.5), True);
      Popiel : constant Ne.U.Result :=
        Ne.Popiel_Churchill_Vertical_Cylinder_Nusselt
          (Ne.U.Exact (1.0E6), Ne.U.Exact (0.7), Ne.U.Exact (2.0));
      Kuehn  : constant Ne.U.Result :=
        Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
          (Ne.U.Exact (1.0E6), Ne.U.Exact (0.7));
   begin
      Assert
        (abs (Rich.Value - Ne.Richardson_Number (4.0, 2.0).Value.Value)
         < 1.0E-12,
         "richardson number with uncertainty");
      Assert
        (abs (Mixed.Value
              - Ne.Mixed_Convection_Nusselt (10.0, 20.0, 3.5, True)
                  .Value
                  .Value)
         < 1.0E-12,
         "mixed convection with uncertainty");
      Assert
        (abs (Popiel.Value
              - Ne.Popiel_Churchill_Vertical_Cylinder_Nusselt (1.0E6, 0.7, 2.0)
                  .Value
                  .Value)
         < 1.0E-12,
         "popiel churchill with uncertainty");
      Assert
        (abs (Kuehn.Value
              - Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (1.0E6, 0.7)
                  .Value
                  .Value)
         < 1.0E-12,
         "kuehn goldstein with uncertainty");
   end;
   Assert
     (Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
        (Ne.U.Measure (-1.0, 0.0), Ne.U.Measure (0.7, 0.0))
        .Kind
      = Invalid_Input,
      "kuehn goldstein invalid input");
end Uncertain_Seam_Tests;
