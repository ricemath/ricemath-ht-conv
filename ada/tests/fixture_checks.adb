with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Tables;
with Ricemath_Ht_Conv;

package body Fixture_Checks is
   use AUnit.Assertions;
   use Fixture_Tables;
   use type Fields.Vector;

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
         Assert
           (Column (Data, "function") = 1
            and Column (Data, "mono") = 15
            and Column (Data, "absent") = 0,
            "column lookup");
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
      Assert
        (Read ("target/ada/reader-test.tsv").Rows (1)
         = Split (ASCII.HT & "x" & ASCII.HT),
         "empty fields preserved");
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

   generic
      with package Numbers is new Ricemath_Ht_Conv.Numerics (<>);
   procedure Check_Valid_Replay (Path : String);
   procedure Check_Valid_Replay (Path : String) is
      package Replay is new Replays (Numbers);
      use Replay;
      use Ricemath_Ht_Conv;
      Data                    : constant Table := Read (Path);
      Index                   : Positive := 1;
      Current, Seen           : Fields.Vector;
      Perturb                 : Boolean := False;
      function Reference
        (Variant : String; Args : Arguments) return Numbers.Estimate_Result;
      function Reference
        (Variant : String; Args : Arguments) return Numbers.Estimate_Result
      is
         pragma Unreferenced (Args);
         Row   : constant Fields.Vector := Current;
         function F (Name : String) return String
         is (Get (Data, Row, Name));
         Fault : constant String := F ("error");
         Name  : constant String :=
           (if Fault /= "-" and Fault /= "NoValue"
            then Fault (14 .. Fault'Last)
            elsif F ("range") = "in"
            then ""
            else F ("range"));
      begin
         Assert (Variant = F ("variant"), "variant passed");
         loop
            Index := Index + 1;
            exit when Index > Data.Rows.Last_Index;
            Current := Data.Rows (Index);
            exit when Get (Data, Current, "function") = F ("function");
         end loop;
         return
           (if Fault = "NoValue"
            then (No_Value, 0, 0, No_Result (""))
            elsif Fault /= "-"
            then (Invalid_Input, Name'Length, 0, Invalid (Name, ""))
            else
              (Success,
               Name'Length,
               0,
               (Name'Length,
                (if Perturb
                 then Numbers.Zero
                 else Numbers.Real_Type (Number (F ("o")))),
                Name)));
      end Reference;
      Total, Errors, Coverage : Natural := 0;
   begin
      --  Given oracle rows, when replayed, then O/X/P and range checks pass.
      for Row of Data.Rows loop
         declare
            Name : constant String := Get (Data, Row, "function");
         begin
            if not Seen.Contains (Name) then
               Seen.Append (Name);
               Index := Data.Rows.Find_Index (Row);
               Current := Row;
               declare
                  Stats : constant Report :=
                    Run (Data, Name, Reference'Access);
               begin
                  Total := Total + Stats.Rows;
                  Errors := Errors + Stats.Error_Rows;
                  Coverage :=
                    Coverage
                    + Stats.Flagged_Rows
                    + Stats.X_Rows
                    + Stats.Mono_Steps;
               end;
            end if;
         end;
      end loop;
      Assert
        (Total = 4026 and Errors = 710 and Coverage > 0, "replay coverage");
      Perturb := True;
      --  Given wrong values or no rows, when replayed, then replay rejects them.
      for Missing in Boolean loop
         Index := 1;
         Current := Data.Rows (1);
         declare
            Stats : constant Report :=
              Run
                (Data,
                 (if Missing
                  then "absent"
                  else Get (Data, Current, "function")),
                 Reference'Access);
         begin
            Assert (Stats.Rows = 0, "invalid replay accepted");
         exception
            when Fixture_Error =>
               null;
         end;
      end loop;
   end Check_Valid_Replay;
   procedure Check_Replay (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Check_Single is new
        Check_Valid_Replay (Ricemath_Ht_Conv.Single);
      procedure Check_Double is new
        Check_Valid_Replay (Ricemath_Ht_Conv.Double);
   begin
      Check_Single ("tests/fixtures/values_f32.tsv");
      Check_Double ("tests/fixtures/values.tsv");
   end Check_Replay;
end Fixture_Checks;
