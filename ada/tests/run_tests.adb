with Ada.Command_Line;
with Fixture_Checks;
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
   package Fixtures is new AUnit.Test_Caller (Fixture_Checks.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create ("public API", Api_Tests.Check_Api'Access));
      Result.Add_Test
        (Fixtures.Create
           ("fixture reader", Fixture_Checks.Check_Reader'Access));
      Result.Add_Test
        (Fixtures.Create
           ("fixture replay", Fixture_Checks.Check_Replay'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
