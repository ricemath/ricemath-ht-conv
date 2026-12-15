with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Tables is
   function Split (Text : String) return Fields.Vector is
      Result : Fields.Vector;
      First  : Positive := Text'First;
   begin
      for Index in Text'Range loop
         if Text (Index) = ASCII.HT then
            Result.Append (Text (First .. Index - 1));
            First := Index + 1;
         end if;
      end loop;
      Result.Append (Text (First .. Text'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line   : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line := Line + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               declare
                  Row : constant Fields.Vector := Split (Text);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := Row;
                  elsif Natural (Row.Length) /= Natural (Result.Columns.Length)
                  then
                     raise Fixture_Error
                       with
                         Path
                         & ":"
                         & Line'Image (2 .. Line'Image'Last)
                         & ": bad row width";
                  else
                     Result.Rows.Append (Row);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with Path & ": no column line";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (Data : Table; Name : String) return Natural
   is (Data.Columns.Find_Index (Name));
   function Get
     (Data : Table; Row : Fields.Vector; Name : String) return String
   is (if Column (Data, Name) = 0
       then raise Fixture_Error with "no column " & Name
       else Row (Column (Data, Name)));

   function Number (Text : String) return Long_Float is
      function From_Bits is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   begin
      if Text = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Text = "inf" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Text = "-inf" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number: " & Text;
   end Number;

   function Optional_Number (Text : String) return Optional_Value
   is (if Text = "-" then (Present => False) else (True, Number (Text)));

   package body Replays is
      use Ricemath_Ht_Conv;
      type Previous is record
         Value, Bound : Long_Float;
      end record;
      package History_Maps is new
        Ada.Containers.Indefinite_Hashed_Maps
          (String,
           Previous,
           Ada.Strings.Hash,
           "=");

      procedure Require (Condition : Boolean; Reason : String);
      procedure Require (Condition : Boolean; Reason : String) is
      begin
         if not Condition then
            raise Fixture_Error with Reason;
         end if;
      end Require;

      function Args_Of (Data : Table; Row : Fields.Vector) return Arguments;
      function Args_Of (Data : Table; Row : Fields.Vector) return Arguments is
         Result : Arguments (1 .. 5);
         Count  : Natural := 0;
      begin
         for Index in 1 .. 5 loop
            declare
               Value : constant Optional_Value :=
                 Optional_Number
                   (Get (Data, Row, "a" & Character'Val (48 + Index)));
            begin
               if Value.Present then
                  Count := Count + 1;
                  Result (Count) := Numbers.Real_Type (Value.Value);
               end if;
            end;
         end loop;
         return Result (1 .. Count);
      end Args_Of;

      procedure Check_Row
        (Data    : Table;
         Row     : Fields.Vector;
         Item    : Numbers.Estimate_Result;
         Stats   : in out Report;
         History : in out History_Maps.Map);
      procedure Check_Row
        (Data    : Table;
         Row     : Fields.Vector;
         Item    : Numbers.Estimate_Result;
         Stats   : in out Report;
         History : in out History_Maps.Map)
      is
         function F (Name : String) return String
         is (Get (Data, Row, Name));
         Fault : constant String := F ("error");
      begin
         if Fault /= "-" then
            Stats.Error_Rows := Stats.Error_Rows + 1;
            Require
              ((if Fault = "NoValue"
                then Item.Kind = No_Value
                else
                  Item.Kind = Invalid_Input
                  and then "InvalidInput:" & Item.Fault.Name = Fault),
               "error kind or field");
            return;
         end if;
         Require (Item.Kind = Success, "expected value");
         declare
            Oracle     : constant Long_Float := Number (F ("o"));
            Unit_Value : constant Long_Float :=
              Long_Float (Numbers.Epsilon) * Number (F ("scale"));
            Bound      : constant Long_Float := Number (F ("k")) * Unit_Value;
            Y          : constant Long_Float := Long_Float (Item.Value.Value);
            X          : constant Optional_Value := Optional_Number (F ("x"));
            Key        : constant String :=
              F ("variant")
              & ASCII.HT
              & F ("a2")
              & ASCII.HT
              & F ("a3")
              & ASCII.HT
              & F ("a4")
              & ASCII.HT
              & F ("a5");
         begin
            Require
              (Item.Value.Out_Of_Range
               = (if F ("range") = "in" then "" else F ("range")),
               "range flag");
            if F ("range") /= "in" then
               Stats.Flagged_Rows := Stats.Flagged_Rows + 1;
            end if;
            Require (Y'Valid and then abs (Y - Oracle) <= Bound, "route O");
            if Unit_Value > 0.0 then
               Stats.Worst :=
                 Long_Float'Max (Stats.Worst, abs (Y - Oracle) / Unit_Value);
            end if;
            if X.Present then
               Stats.X_Rows := Stats.X_Rows + 1;
               Require
                 (abs (Y - X.Value) <= Bound + abs (X.Value - Oracle),
                  "route X");
            end if;
            if F ("mono") = "up" then
               if History.Contains (Key) then
                  Stats.Mono_Steps := Stats.Mono_Steps + 1;
                  Require
                    (History (Key).Value - Y
                     <= 2.0 * Long_Float'Max (Bound, History (Key).Bound),
                     "route P");
               end if;
               History.Include (Key, (Y, Bound));
            end if;
         end;
      end Check_Row;

      function Run
        (Data     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Variant : String; Args : Arguments)
              return Numbers.Estimate_Result) return Report
      is
         Stats   : Report;
         History : History_Maps.Map;
      begin
         for Row of Data.Rows loop
            if Get (Data, Row, "function") = Name then
               Stats.Rows := Stats.Rows + 1;
               Check_Row
                 (Data,
                  Row,
                  Evaluate (Get (Data, Row, "variant"), Args_Of (Data, Row)),
                  Stats,
                  History);
            end if;
         end loop;
         Require (Stats.Rows > 0, "no rows of " & Name);
         return Stats;
      end Run;
   end Replays;
end Fixture_Tables;
