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
      procedure Check_File (Path : String);
      procedure Check_File (Path : String) is
         Data : constant Table := Read (Path);
      begin
         Assert
           (Natural (Data.Rows.Length) = 4026
            and Natural (Data.Columns.Length) = 15,
            "Go reader counts");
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
      Ada.Text_IO.Put_Line (File, "bad");
      Ada.Text_IO.Close (File);
      Assert (Number ("1.25") = 1.25, "decimal number");
      Assert (not Number ("nan")'Valid, "NaN field");
      Assert (Number ("inf") > Long_Float'Last, "positive infinity");
      Assert (Number ("-inf") < -Long_Float'Last, "negative infinity");
      --  Given a bad row, when read, then its physical line is in the error.
      declare
         Data : constant Table := Read ("target/ada/reader-test.tsv");
      begin
         Assert (False, "bad row accepted:" & Data.Rows.Length'Image);
      end;
   exception
      when Fault : Fixture_Error =>
         Assert
           (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (Fault), ": 4:")
            > 0,
            "bad row must name line 4");
   end Check_Reader;
   generic
      with package N is new Ricemath_Ht_Conv.Numerics (<>);
   procedure Check_Valid_Replay (Path : String);
   procedure Check_Valid_Replay (Path : String) is
      package Replay is new Replays (N);
      use Replay;
      use Ricemath_Ht_Conv;
      Data    : constant Table := Read (Path);
      Index   : Positive := 1;
      Current : Fields.Vector;
      Perturb : Boolean := False;
      function Reference
        (Variant : String; Args : Arguments) return N.Estimate_Result;
      function Reference
        (Variant : String; Args : Arguments) return N.Estimate_Result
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
                (if Perturb then N.Zero else N.Real_Type (Number (F ("o")))),
                Name)));
      end Reference;
      Stats   : Report;
   begin
      --  Given oracle rows, when replayed, then O/X/P and range checks pass.
      while Get (Data, Data.Rows (Index), "function") /= "gnielinski_nusselt"
      loop
         Index := Index + 1;
      end loop;
      Current := Data.Rows (Index);
      Stats := Run (Data, "gnielinski_nusselt", Reference'Access);
      Assert
        (Stats.Error_Rows > 0
         and Stats.Flagged_Rows > 0
         and Stats.X_Rows > 0
         and Stats.Mono_Steps > 0,
         "O/X/P coverage");
      Perturb := True;
      Index := 1;
      Current := Data.Rows (1);
      --  Given wrong values, when replayed, then reject them.
      declare
         Invalid : constant Report :=
           Run (Data, Get (Data, Current, "function"), Reference'Access);
      begin
         Assert (False, "invalid replay accepted:" & Invalid.Rows'Image);
      exception
         when Fixture_Error =>
            null;
      end;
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
