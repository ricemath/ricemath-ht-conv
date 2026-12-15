with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;

procedure Replay
  (Item     : Fixture_Reader.Table;
   Name     : String;
   Result   : out Fixture_Reader.Report;
   Failures : in out Fixture_Reader.Field_Vectors.Vector)
is
   use Fixture_Reader;
   use Ricemath_Ht_Conv;
   use Numbers;

   type Step is record
      Value, Bound : Long_Float;
   end record;
   package Step_Maps is new
     Ada.Containers.Indefinite_Hashed_Maps
       (String,
        Step,
        Ada.Strings.Hash,
        "=");

   Tab : constant Character := Character'Val (9);

   C_Function : constant Natural := Col (Item, "function");
   C_Variant  : constant Natural := Col (Item, "variant");
   C_Error    : constant Natural := Col (Item, "error");
   C_O        : constant Natural := Col (Item, "o");
   C_Scale    : constant Natural := Col (Item, "scale");
   C_K        : constant Natural := Col (Item, "k");
   C_Range    : constant Natural := Col (Item, "range");
   C_X        : constant Natural := Col (Item, "x");
   C_Mono     : constant Natural := Col (Item, "mono");
   C_A1       : constant Natural := Col (Item, "a1");
   Eps        : constant Long_Float := Long_Float (Epsilon);

   Last : Step_Maps.Map;

   procedure Fail (At_Row, Text : String);
   procedure Fail (At_Row, Text : String) is
   begin
      Failures.Append (At_Row & ": " & Text);
   end Fail;

   procedure Check_Error
     (At_Row : String; Want : String; Got : Estimate_Result);
   procedure Check_Error
     (At_Row : String; Want : String; Got : Estimate_Result)
   is
      Prefix : constant String := "InvalidInput:";
      Good   : Boolean;
   begin
      if Want'Length > Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         Good :=
           Got.Kind = Invalid_Input
           and then Got.Fault.Name
                    = Want (Want'First + Prefix'Length .. Want'Last);
      else
         Good := Got.Kind = No_Value;
      end if;
      if not Good then
         Fail
           (At_Row,
            "expected " & Want & ", got kind " & Status_Kind'Image (Got.Kind));
      end if;
   end Check_Error;

   procedure Check_Value
     (At_Row   : String;
      R        : Row;
      Got      : Estimate_Result;
      Y, Bound : out Long_Float);
   procedure Check_Value
     (At_Row   : String;
      R        : Row;
      Got      : Estimate_Result;
      Y, Bound : out Long_Float)
   is
      O    : constant Long_Float := Number (R (C_O));
      Unit : constant Long_Float := Eps * Number (R (C_Scale));
      Want : constant String :=
        (if R (C_Range) = "in" then "" else R (C_Range));
   begin
      Y := Long_Float (Got.Value.Value);
      Bound := Number (R (C_K)) * Unit;
      if Want /= "" then
         Result.Flagged_Rows := Result.Flagged_Rows + 1;
      end if;
      if Got.Value.Out_Of_Range /= Want then
         Fail
           (At_Row,
            "range: got " & Got.Value.Out_Of_Range & ", expected " & Want);
      end if;
      if Unit > 0.0 then
         Result.Worst := Long_Float'Max (Result.Worst, abs (Y - O) / Unit);
      end if;
      if Y /= Y or else not (abs (Y - O) <= Bound) then
         Fail
           (At_Row,
            "route O: got "
            & Long_Float'Image (Y)
            & ", oracle "
            & Long_Float'Image (O));
      end if;
      if R (C_X) /= "-" then
         declare
            X : constant Long_Float := Number (R (C_X));
         begin
            Result.X_Rows := Result.X_Rows + 1;
            if Y /= Y or else not (abs (Y - X) <= Bound + abs (X - O)) then
               Fail (At_Row, "route X: got " & Long_Float'Image (Y));
            end if;
         end;
      end if;
   end Check_Value;

   procedure Check_Mono (At_Row : String; R : Row; Y, Bound : Long_Float);
   procedure Check_Mono (At_Row : String; R : Row; Y, Bound : Long_Float) is
      Key : constant String :=
        R (C_Variant)
        & Tab
        & R (C_A1 + 1)
        & Tab
        & R (C_A1 + 2)
        & Tab
        & R (C_A1 + 3)
        & Tab
        & R (C_A1 + 4);
      Pos : constant Step_Maps.Cursor := Last.Find (Key);
   begin
      if Step_Maps.Has_Element (Pos) then
         Result.Mono_Steps := Result.Mono_Steps + 1;
         declare
            Prev : constant Step := Step_Maps.Element (Pos);
         begin
            if Y /= Y
              or else not (Prev.Value - Y
                           <= 2.0 * Long_Float'Max (Bound, Prev.Bound))
            then
               Fail (At_Row, "route P: not rising");
            end if;
         end;
      end if;
      Last.Include (Key, (Y, Bound));
   end Check_Mono;

begin
   Result := (others => <>);
   for R of Item.Rows loop
      if R (C_Function) = Name then
         Result.Rows := Result.Rows + 1;
         declare
            Count : Natural := 0;
         begin
            for I in 1 .. 5 loop
               if R (C_A1 + I - 1) /= "-" then
                  Count := Count + 1;
               end if;
            end loop;
            declare
               A    : Args (1 .. Count);
               Next : Natural := 0;
            begin
               for I in 1 .. 5 loop
                  if R (C_A1 + I - 1) /= "-" then
                     Next := Next + 1;
                     A (Next) := Real_Type (Number (R (C_A1 + I - 1)));
                  end if;
               end loop;
               declare
                  At_Row   : constant String :=
                    Name & " variant=" & R (C_Variant);
                  Got      : constant Estimate_Result := F (R (C_Variant), A);
                  Y, Bound : Long_Float;
               begin
                  if R (C_Error) /= "-" then
                     Result.Error_Rows := Result.Error_Rows + 1;
                     Check_Error (At_Row, R (C_Error), Got);
                  elsif Got.Kind /= Success then
                     Fail
                       (At_Row,
                        "expected a value, got kind "
                        & Status_Kind'Image (Got.Kind));
                  else
                     Check_Value (At_Row, R, Got, Y, Bound);
                     if R (C_Mono) = "up" then
                        Check_Mono (At_Row, R, Y, Bound);
                     end if;
                  end if;
               end;
            end;
         end;
      end if;
   end loop;
   if Result.Rows = 0 then
      Fail (Name, "no rows");
   end if;
end Replay;
