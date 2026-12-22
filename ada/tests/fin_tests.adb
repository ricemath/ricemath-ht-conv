with AUnit.Assertions;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Fin;

--  Given generated fin references, when either precision runs, then all
--  eight functions meet the Rust roundoff bounds and reject invalid input.

procedure Fin_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   generic
      with package Numbers is new Numerics (<>);
   procedure Check;
   procedure Check is
      use Numbers;
      package F is new Ricemath_Ht_Conv.Fin (Numbers);
      use F;
      T     : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/fin/fin.tsv");
      function Call
        (Name : String; A, B, C : Real_Type) return Estimate_Result;
      function Call (Name : String; A, B, C : Real_Type) return Estimate_Result
      is
      begin
         if Name = "straight_fin_efficiency_adiabatic_tip" then
            return Straight_Fin_Efficiency_Adiabatic_Tip (A);
         elsif Name = "straight_fin_efficiency_convective_tip" then
            return Straight_Fin_Efficiency_Convective_Tip (A, B);
         elsif Name = "pin_fin_efficiency_adiabatic_tip" then
            return Pin_Fin_Efficiency_Adiabatic_Tip (A);
         elsif Name = "pin_fin_efficiency_convective_tip" then
            return Pin_Fin_Efficiency_Convective_Tip (A, B);
         elsif Name = "annular_fin_efficiency_adiabatic_tip" then
            return Annular_Fin_Efficiency_Adiabatic_Tip (A, B);
         elsif Name = "annular_fin_efficiency_convective_tip" then
            return Annular_Fin_Efficiency_Convective_Tip (A, B, C);
         elsif Name = "corrected_fin_length" then
            return Corrected_Fin_Length (A, B);
         end if;
         Assert (Name = "overall_surface_efficiency", "known fin name");
         return Overall_Surface_Efficiency (A, B, C);
      end Call;
      function Num (S : String) return Real_Type
      is (Real_Type (Fixture_Reader.Number (S)));
      procedure Check_Example
        (Name : String; A, B, C, Expected : Real_Type; Printed : String);
      procedure Check_Example
        (Name : String; A, B, C, Expected : Real_Type; Printed : String)
      is
         R     : constant Estimate_Result := Call (Name, A, B, C);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         Assert
           (R.Kind = Success
            and then abs (R.Value.Value - Expected)
                     <= (8.0 * Epsilon + 5.0E-12) * abs Expected,
            "documented output " & Name);
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "docs/ada.md");
         while not Ada.Text_IO.End_Of_File (File) loop
            Found :=
              Found
              or else Ada.Strings.Fixed.Index
                        (Ada.Text_IO.Get_Line (File),
                         "--  Value.Value.Value = " & Printed & " ")
                      > 0;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "documented rounded value " & Name);
      end Check_Example;
      Count : Natural := 0;
   begin
      Check_Example
        ("straight_fin_efficiency_adiabatic_tip",
         1.0,
         0.0,
         0.0,
         0.761594155956,
         "0.761594155956");
      Check_Example
        ("straight_fin_efficiency_convective_tip",
         1.0,
         0.125,
         0.0,
         0.719580186121,
         "0.719580186121");
      Check_Example
        ("pin_fin_efficiency_adiabatic_tip",
         1.0,
         0.0,
         0.0,
         0.761594155956,
         "0.761594155956");
      Check_Example
        ("pin_fin_efficiency_convective_tip",
         1.0,
         0.125,
         0.0,
         0.719580186121,
         "0.719580186121");
      Check_Example
        ("corrected_fin_length",
         0.02,
         0.001,
         0.0,
         0.0210000000000,
         "0.0210000000000");
      Check_Example
        ("overall_surface_efficiency",
         0.8,
         0.75,
         1.0,
         0.850000000000,
         "0.850000000000");
      Check_Example
        ("annular_fin_efficiency_adiabatic_tip",
         1.0,
         2.0,
         0.0,
         0.691539772136,
         "0.691539772136");
      Check_Example
        ("annular_fin_efficiency_convective_tip",
         1.0,
         2.0,
         0.125,
         0.637204776010,
         "0.637204776010");
      for Row of T.Rows loop
         declare
            Name     : constant String := Row (0);
            R        : constant Estimate_Result :=
              Call (Name, Num (Row (1)), Num (Row (2)), Num (Row (3)));
            Expected : constant Real_Type := Num (Row (4));
         begin
            Assert (R.Kind = Success, Name);
            Assert
              (R.Value.Name_Length = 0
               and then abs (R.Value.Value - Expected)
                        <= Num (Row (5)) * Epsilon * abs Expected,
               Name);
            Assert
              (Call (Name, -1.0, 2.0, 0.0).Kind = Invalid_Input,
               "invalid " & Name);
            Count := Count + 1;
         end;
      end loop;
      Assert (Count > 80, "fin reference coverage");
      Assert
        (Corrected_Fin_Length (0.0, 0.0).Value.Value = 0.0,
         "zero corrected length");
      Assert
        (Overall_Surface_Efficiency (0.0, 1.0, 1.0).Value.Value = 0.0,
         "zero surface efficiency");
      Assert
        (Annular_Fin_Efficiency_Adiabatic_Tip (1.0, 1.0).Value.Value = 1.0,
         "zero annular length");
      Assert
        (Annular_Fin_Efficiency_Convective_Tip (2.0, 1.0, -1.0).Fault.Name
         = "outer_mr",
         "argument order");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check;
   Single_Check;
end Fin_Tests;
