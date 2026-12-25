with Fin_Tests;
with Phase_Change_Tests;
with Uncertain_Tests;
with Uncertain_Turbulent_Tests;
with Uncertain_Fin_Tests;
with Uncertain_Part2_Tests;
with Uncertain_Plate_Tests;
with Uncertain_Cylinder_Tests;
with Uncertain_Entry_Tests;
with Uncertain_More_Tests;
with Uncertain_Seam_Tests;
with Docs_Tests;
with Convection_Tests;
with Laminar_Tests;
with Turbulent_Tests;
with Tube_Bank_Tests;
with Plate_Tests;
with Ada.Containers;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv.Float_Ops;
with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Ht_Conv;

procedure Run_Tests is
   package Api_Tests is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Check_Api (Test : in out Fixture);
      procedure Check_Helpers (Test : in out Fixture);
      procedure Check_Reader (Test : in out Fixture);
      procedure Check_Replay (Test : in out Fixture);
   end Api_Tests;
   package body Api_Tests is
      use AUnit.Assertions;
      use Ricemath_Ht_Conv;
      generic
         with package Numbers is new Numerics (<>);
      procedure Check_Numbers
        (Expected_Epsilon, Expected_Max, Expected_Min : Long_Float;
         Expected_Mantissa                            : Positive);
      procedure Check_Numbers
        (Expected_Epsilon, Expected_Max, Expected_Min : Long_Float;
         Expected_Mantissa                            : Positive)
      is
         use Numbers;
         Inside  : constant Estimate := (0, Two, "");
         Outside : constant Estimate := (2, Two, "ra");
      begin
         Assert
           (Zero = 0.0
            and One = 1.0
            and Two = 2.0
            and Half = 0.5
            and Epsilon = Real_Type (Expected_Epsilon)
            and Max = Real_Type (Expected_Max)
            and Min_Positive = Real_Type (Expected_Min)
            and Mantissa_Digits = Expected_Mantissa
            and not Nan'Valid,
            "Rust constants");
         Assert
           (In_Range (Inside)
            and Checked (Inside).Value = Two
            and not In_Range (Outside)
            and Checked (Outside).Fault.Kind = Out_Of_Range
            and Display (Checked (Outside).Fault)
                = "ra is outside the validity range of the correlation",
            "estimate value and range error");
      end Check_Numbers;
      procedure Check_Single is new Check_Numbers (Single);
      procedure Check_Double is new Check_Numbers (Double);
      procedure Check_Text (Fault : Error; Expected : String);
      procedure Check_Text (Fault : Error; Expected : String) is
      begin
         Assert (Display (Fault) = Expected, "Rust Display text");
      end Check_Text;
      generic
         type Real is digits <>;
      procedure Check_Math;
      procedure Check_Math is
         package Ops is new Ricemath_Ht_Conv.Float_Ops (Real);
         use Ops;
         X : constant Real := 2.0**(-30);
         N : constant Real := From_F64 (Fixture_Reader.Number ("nan"));
         I : constant Real := From_F64 (Fixture_Reader.Number ("inf"));
      begin
         Assert
           (From_F64 (0.1) = Real (Long_Float'(0.1))
            and To_F64 (0.5) = 0.5
            and Is_Nan (N)
            and not Is_Finite (I)
            and Is_Finite (1.0),
            "Go conversion and classification cases");
         Assert
           (Abs_Of (-2.5) = 2.5
            and Sqrt (9.0) = 3.0
            and abs (Cbrt (-8.0) + 2.0) <= 4.0 * Real'Model_Epsilon
            and abs (Powf (2.0, 10.0) - 1024.0) <= 4096.0 * Real'Model_Epsilon
            and Exp (0.0) = 1.0
            and Exp_M1 (0.0) = 0.0
            and Ln (1.0) = 0.0
            and Ln_1P (0.0) = 0.0,
            "Go math helper cases within four epsilon");
         Assert
           (abs (Exp_M1 (X) - X) <= X * X and abs (Ln_1P (X) - X) <= X * X,
            "Go cancellation cases");
         Assert
           (Is_Nan (Sqrt (-1.0))
            and Is_Nan (Ln (-1.0))
            and not Is_Finite (Ln (0.0))
            and Exp (-I) = 0.0
            and Is_Nan (Exp (N)),
            "special math values");
         Assert (1.0 / Abs_Of (-0.0) > 0.0, "absolute zero has positive sign");
      end Check_Math;
      procedure Check_Float is new Check_Math (Float);
      procedure Check_Long is new Check_Math (Long_Float);
      procedure Check_Helpers (Test : in out Fixture) is
         pragma Unreferenced (Test);
      begin
         Check_Float;
         Check_Long;
      end Check_Helpers;

      procedure Check_Reader (Test : in out Fixture) is
         pragma Unreferenced (Test);
         use Ada.Text_IO;
         use type Ada.Containers.Count_Type;
         File : File_Type;
         Path : constant String := "target/ada/bad-row.tsv";
         procedure Check_Table (Name : String);
         procedure Check_Table (Name : String) is
            T : constant Fixture_Reader.Table :=
              Fixture_Reader.Read ("tests/fixtures/" & Name);
         begin
            Assert
              (T.Rows.Length = 4026 and T.Columns.Length = 15,
               "Go reader row and column counts: " & Name);
            Assert
              (Fixture_Reader.Col (T, "function") = 0
               and Fixture_Reader.Col (T, "mono") = 14,
               "column names");
         end Check_Table;
      begin
         Check_Table ("values.tsv");
         Check_Table ("values_f32.tsv");
         Create (File, Out_File, Path);
         Put_Line (File, "# comment");
         Put_Line (File, "a" & ASCII.HT & "b");
         Put_Line (File, "one");
         Close (File);
         begin
            declare
               T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
            begin
               Assert (T.Rows.Is_Empty, "bad row was accepted");
            end;
            Assert (False, "bad row must raise");
         exception
            when E : Fixture_Reader.Format_Error =>
               Assert
                 (Ada.Strings.Fixed.Index
                    (Ada.Exceptions.Exception_Message (E), ": 3:")
                  > 0,
                  "bad row names line three");
         end;
         Create (File, Out_File, Path);
         Put_Line (File, "a" & ASCII.HT & "b");
         Put_Line (File, ASCII.HT & "");
         Close (File);
         declare
            T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
         begin
            Assert
              (T.Rows (0) (0) = "" and T.Rows (0) (1) = "",
               "empty fields survive");
         end;
      end Check_Reader;

      procedure Check_Replay (Test : in out Fixture) is
         pragma Unreferenced (Test);
         use Fixture_Reader;
         use Double;
         type Args is array (Positive range <>) of Long_Float;
         T        : constant Table := Read ("tests/fixtures/values.tsv");
         Reported : Report;
         Failures : Field_Vectors.Vector;
         Current  : Natural := 0;
         Bad      : Boolean := False;
         function Echo (Variant : String; A : Args) return Estimate_Result;
         function Echo (Variant : String; A : Args) return Estimate_Result is
            pragma Unreferenced (Variant, A);
            R : Row;
         begin
            while T.Rows (Current) (Col (T, "function"))
              /= "gnielinski_nusselt"
            loop
               Current := Current + 1;
            end loop;
            R := T.Rows (Current);
            Current := Current + 1;
            declare
               E    : constant String := R (Col (T, "error"));
               Flag : constant String := R (Col (T, "range"));
               Name : constant String := (if Flag = "in" then "" else Flag);
            begin
               if E = "NoValue" then
                  return (No_Value, 0, 0, No_Result (""));
               elsif E /= "-" then
                  return
                    (Invalid_Input,
                     E'Length - 13,
                     0,
                     Invalid (E (E'First + 13 .. E'Last), ""));
               end if;
               return
                 (Success,
                  Name'Length,
                  0,
                  (Name_Length  => Name'Length,
                   Value        =>
                     (if Bad then 0.0 else Number (R (Col (T, "o")))),
                   Out_Of_Range => Name));
            end;
         end Echo;
         procedure Run_Replay is new Replay (Double, Args, Echo);
      begin
         Convection_Tests;
         Plate_Tests;
         Laminar_Tests;
         Turbulent_Tests;
         Tube_Bank_Tests;
         Docs_Tests;
         Fin_Tests;
         Phase_Change_Tests;
         Uncertain_Tests;
         Uncertain_Turbulent_Tests;
         Uncertain_Fin_Tests;
         Uncertain_Part2_Tests;
         Uncertain_Plate_Tests;
         Uncertain_Cylinder_Tests;
         Uncertain_Entry_Tests;
         Uncertain_More_Tests;
         Uncertain_Seam_Tests;
         Run_Replay (T, "gnielinski_nusselt", Reported, Failures);
         Assert
           (Failures.Is_Empty
            and Reported.Rows > 0
            and Reported.Error_Rows > 0
            and Reported.X_Rows > 0
            and Reported.Mono_Steps > 0,
            "replay accepts oracle and errors");
         Bad := True;
         Current := 0;
         Run_Replay (T, "gnielinski_nusselt", Reported, Failures);
         Assert (not Failures.Is_Empty, "replay rejects wrong values");
      end Check_Replay;
      procedure Check_Api (Test : in out Fixture) is
         pragma Unreferenced (Test);
         File  : Ada.Text_IO.File_Type;
         Found : Boolean := False;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            Found :=
              (Ada.Text_IO.Get_Line (File) = "version = """ & Version & """")
              or Found;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Version equals Cargo.toml");
         Check_Text
           (Invalid ("re", "must be finite and greater than 0"),
            "invalid input re: must be finite and greater than 0");
         Check_Text
           (Invalid ("ra", "must be finite and at least 0"),
            "invalid input ra: must be finite and at least 0");
         Check_Text (No_Result ("r"), "no value: r");
         Check_Text
           (Outside_Range ("pr"),
            "pr is outside the validity range of the correlation");
         Check_Text (Invalid ("", ""), "invalid input : ");
         Check_Text (No_Result (""), "no value: ");
         Check_Single
           (2.0**(-23), (2.0**24 - 1.0) * 2.0**104, 2.0**(-126), 24);
         Check_Double
           (2.0**(-52), (2.0 - 2.0**(-52)) * 2.0**1023, 2.0**(-1022), 53);
      end Check_Api;
   end Api_Tests;
   use type AUnit.Status;
   package Caller is new AUnit.Test_Caller (Api_Tests.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("public API", Api_Tests.Check_Api'Access));
      Result.Add_Test
        (Caller.Create ("float helpers", Api_Tests.Check_Helpers'Access));
      Result.Add_Test
        (Caller.Create ("fixture reader", Api_Tests.Check_Reader'Access));
      Result.Add_Test
        (Caller.Create ("fixture replay", Api_Tests.Check_Replay'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
