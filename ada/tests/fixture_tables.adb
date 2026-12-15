with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Ada.Strings.Fixed;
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
                         & Ada.Strings.Fixed.Trim
                             (Natural'Image (Line), Ada.Strings.Both)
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

   function Column (Data : Table; Name : String) return Natural is
   begin
      for Index in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns (Index) = Name then
            return Index;
         end if;
      end loop;
      return 0;
   end Column;

   function Get
     (Data : Table; Row : Fields.Vector; Name : String) return String
   is
      Index : constant Natural := Column (Data, Name);
   begin
      if Index = 0 then
         raise Fixture_Error with "no column " & Name;
      end if;
      return Row (Index);
   end Get;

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

   function Optional_Number (Text : String) return Optional_Value is
   begin
      if Text = "-" then
         return (Present => False);
      end if;
      return (True, Number (Text));
   end Optional_Number;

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

      function Check_Value
        (Data  : Table;
         Row   : Fields.Vector;
         Item  : Numbers.Estimate_Result;
         Stats : in out Report) return Previous;
      function Check_Value
        (Data  : Table;
         Row   : Fields.Vector;
         Item  : Numbers.Estimate_Result;
         Stats : in out Report) return Previous
      is
         Oracle     : constant Long_Float := Number (Get (Data, Row, "o"));
         Unit_Value : constant Long_Float :=
           Long_Float (Numbers.Epsilon) * Number (Get (Data, Row, "scale"));
         Bound      : constant Long_Float :=
           Number (Get (Data, Row, "k")) * Unit_Value;
         Y          : constant Long_Float := Long_Float (Item.Value.Value);
         Flag       : constant String := Get (Data, Row, "range");
         X          : constant Optional_Value :=
           Optional_Number (Get (Data, Row, "x"));
      begin
         Require
           ((if Flag = "in"
             then Item.Value.Name_Length = 0
             else Item.Value.Out_Of_Range = Flag),
            "range flag");
         if Flag /= "in" then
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
              (abs (Y - X.Value) <= Bound + abs (X.Value - Oracle), "route X");
         end if;
         return (Y, Bound);
      end Check_Value;

      procedure Check_Mono
        (Data    : Table;
         Row     : Fields.Vector;
         Item    : Previous;
         History : in out History_Maps.Map;
         Stats   : in out Report);
      procedure Check_Mono
        (Data    : Table;
         Row     : Fields.Vector;
         Item    : Previous;
         History : in out History_Maps.Map;
         Stats   : in out Report)
      is
         Key : Fields.Vector;
      begin
         if Get (Data, Row, "mono") /= "up" then
            return;
         end if;
         Key.Append (Get (Data, Row, "variant"));
         for Index in 2 .. 5 loop
            Key.Append (Get (Data, Row, "a" & Character'Val (48 + Index)));
         end loop;
         declare
            Text : constant String :=
              Key (1)
              & ASCII.HT
              & Key (2)
              & ASCII.HT
              & Key (3)
              & ASCII.HT
              & Key (4)
              & ASCII.HT
              & Key (5);
         begin
            if History.Contains (Text) then
               Stats.Mono_Steps := Stats.Mono_Steps + 1;
               Require
                 (History (Text).Value - Item.Value
                  <= 2.0 * Long_Float'Max (Item.Bound, History (Text).Bound),
                  "route P");
            end if;
            History.Include (Text, Item);
         end;
      end Check_Mono;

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
               declare
                  Item  : constant Numbers.Estimate_Result :=
                    Evaluate (Get (Data, Row, "variant"), Args_Of (Data, Row));
                  Fault : constant String := Get (Data, Row, "error");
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
                  else
                     Require (Item.Kind = Success, "expected value");
                     Check_Mono
                       (Data,
                        Row,
                        Check_Value (Data, Row, Item, Stats),
                        History,
                        Stats);
                  end if;
               end;
            end if;
         end loop;
         Require (Stats.Rows > 0, "no rows of " & Name);
         return Stats;
      end Run;
   end Replays;
end Fixture_Tables;
