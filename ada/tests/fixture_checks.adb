with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Tables;
with Ricemath_Ht_Conv;

package body Fixture_Checks is
   use AUnit.Assertions;
   use Fixture_Tables;

   procedure Check_Reader (Test : in out Fixture) is
      pragma Unreferenced (Test);
      File : Ada.Text_IO.File_Type;
      Bad  : Boolean := False;
      procedure Check_File (Path : String);
      procedure Check_File (Path : String) is
         Data : constant Table := Read (Path);
      begin
         Assert (Natural (Data.Rows.Length) = 4026, "Go reader row count");
         Assert (Natural (Data.Columns.Length) = 15, "all columns");
         Assert (Column (Data, "function") = 1, "column lookup");
         Assert (Column (Data, "mono") = 15, "last column");
         Assert (Column (Data, "absent") = 0, "absent column");
      end Check_File;
   begin
      --  Given each fixture, when read, then counts match TestSharedFixtures.
      Check_File ("tests/fixtures/values.tsv");
      Check_File ("tests/fixtures/values_f32.tsv");
      Ada.Text_IO.Create
        (File, Ada.Text_IO.Out_File, "target/ada/reader-test.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b" & ASCII.HT);
      Ada.Text_IO.Put_Line (File, ASCII.HT & "x" & ASCII.HT);
      Ada.Text_IO.Close (File);
      declare
         Data : constant Table := Read ("target/ada/reader-test.tsv");
      begin
         Assert (Natural (Data.Rows.Length) = 1, "one row");
         Assert (Data.Rows (1).Element (1) = "", "leading empty field");
         Assert (Data.Rows (1).Element (3) = "", "trailing empty field");
      end;
      Ada.Text_IO.Open
        (File, Ada.Text_IO.Append_File, "target/ada/reader-test.tsv");
      Ada.Text_IO.Put_Line (File, "bad");
      Ada.Text_IO.Close (File);
      --  Given a bad row, when read, then its physical line is in the error.
      begin
         declare
            Data : constant Table := Read ("target/ada/reader-test.tsv");
         begin
            Assert (Data.Rows.Is_Empty, "bad row accepted");
         end;
      exception
         when Fault : Fixture_Error =>
            Bad :=
              Ada.Strings.Fixed.Index
                (Ada.Exceptions.Exception_Message (Fault), ":4:")
              > 0;
      end;
      Assert (Bad, "bad row must name line 4");
      Assert (not Optional_Number ("-").Present, "absent number");
      Assert (Number ("1.25") = 1.25, "decimal number");
      Assert (not Number ("nan")'Valid, "NaN field");
      Assert (Number ("inf") > Long_Float'Last, "positive infinity");
      Assert (Number ("-inf") < -Long_Float'Last, "negative infinity");
      Bad := False;
      begin
         declare
            Value : constant Long_Float := Number ("");
         begin
            Assert (Value = 0.0, "empty numeric field accepted");
         end;
      exception
         when Fixture_Error =>
            Bad := True;
      end;
      Assert (Bad, "empty numeric field rejected");
   end Check_Reader;

   function Select_Rows (Data : Table; Name : String) return Table;
   function Select_Rows (Data : Table; Name : String) return Table is
      Result : Table := (Data.Columns, Row_Lists.Empty_Vector);
   begin
      for Row of Data.Rows loop
         if Get (Data, Row, "function") = Name then
            Result.Rows.Append (Row);
         end if;
      end loop;
      return Result;
   end Select_Rows;

   generic
      with package Numbers is new Ricemath_Ht_Conv.Numerics (<>);
   procedure Check_Valid_Replay (Path : String);
   procedure Check_Valid_Replay (Path : String) is
      package Replay is new Replays (Numbers);
      use Replay;
      use Ricemath_Ht_Conv;
      Data                                  : constant Table := Read (Path);
      Index                                 : Positive := 1;
      Selected                              : Table;
      Seen                                  : Fields.Vector;
      function Reference
        (Variant : String; Args : Arguments) return Numbers.Estimate_Result;
      function Reference
        (Variant : String; Args : Arguments) return Numbers.Estimate_Result
      is
         pragma Unreferenced (Args);
         Row    : constant Fields.Vector := Selected.Rows (Index);
         Fault  : constant String := Get (Data, Row, "error");
         Flag   : constant String := Get (Data, Row, "range");
         Prefix : constant String := "InvalidInput:";
      begin
         Assert (Variant = Get (Data, Row, "variant"), "variant passed");
         Index := Index + 1;
         if Fault = "NoValue" then
            return (No_Value, 0, 0, No_Result (""));
         elsif Fault /= "-" then
            declare
               Name : constant String :=
                 Fault (Fault'First + Prefix'Length .. Fault'Last);
            begin
               return (Invalid_Input, Name'Length, 0, Invalid (Name, ""));
            end;
         end if;
         declare
            Name : constant String := (if Flag = "in" then "" else Flag);
            Y    : constant Numbers.Real_Type :=
              Numbers.Real_Type (Number (Get (Data, Row, "o")));
         begin
            return (Success, Name'Length, 0, (Name'Length, Y, Name));
         end;
      end Reference;
      Total, Errors, Flags, Routes_X, Steps : Natural := 0;
   begin
      --  Given oracle rows, when replayed, then all check paths accept them.
      for Row of Data.Rows loop
         declare
            Name : constant String := Get (Data, Row, "function");
         begin
            if not Seen.Contains (Name) then
               Seen.Append (Name);
               Selected := Select_Rows (Data, Name);
               Index := 1;
               declare
                  Stats : constant Report :=
                    Run (Selected, Name, Reference'Access);
               begin
                  Total := Total + Stats.Rows;
                  Errors := Errors + Stats.Error_Rows;
                  Flags := Flags + Stats.Flagged_Rows;
                  Routes_X := Routes_X + Stats.X_Rows;
                  Steps := Steps + Stats.Mono_Steps;
               end;
            end if;
         end;
      end loop;
      Assert (Total = 4026 and Errors = 710, "Go reader and error counts");
      Assert (Flags > 0 and Routes_X > 0 and Steps > 0, "O/X/P and range");
   end Check_Valid_Replay;

   procedure Check_Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      package Replay is new Replays (Ricemath_Ht_Conv.Double);
      use Replay;
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      function Identity
        (Variant : String; Args : Arguments)
         return Ricemath_Ht_Conv.Double.Estimate_Result;
      function Identity
        (Variant : String; Args : Arguments)
         return Ricemath_Ht_Conv.Double.Estimate_Result
      is
         pragma Unreferenced (Variant);
      begin
         return (Ricemath_Ht_Conv.Success, 0, 0, (0, Args (1), ""));
      end Identity;
      procedure Check_Single is new
        Check_Valid_Replay (Ricemath_Ht_Conv.Single);
      procedure Check_Double is new
        Check_Valid_Replay (Ricemath_Ht_Conv.Double);
      Bad  : Boolean := False;
   begin
      Check_Single ("tests/fixtures/values_f32.tsv");
      Check_Double ("tests/fixtures/values.tsv");
      --  Given wrong values, when replayed, then route O rejects the result.
      begin
         declare
            Result : constant Report :=
              Run
                (Data, Get (Data, Data.Rows (1), "function"), Identity'Access);
         begin
            Assert (Result.Rows = 0, "perturbed result accepted");
         end;
      exception
         when Fixture_Error =>
            Bad := True;
      end;
      Assert (Bad, "replay rejects wrong values");
      Bad := False;
      begin
         declare
            Result : constant Report := Run (Data, "absent", Identity'Access);
         begin
            Assert (Result.Rows > 0, "missing function accepted");
         end;
      exception
         when Fixture_Error =>
            Bad := True;
      end;
      Assert (Bad, "replay rejects missing rows");
   end Check_Replay;
end Fixture_Checks;
