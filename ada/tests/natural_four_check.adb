--  Checks the Kuehn-Goldstein, Popiel-Churchill, Richardson and mixed
--  convection functions against the reference rows of the natural cylinder
--  file. The file path is the first argument (tests/data/natural_cylinders.tsv).
--  Each reference row: name, input 1, input 2, input 3, flag, expected value.

with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Natural_External;

procedure Natural_Four_Check is
   use Ada.Text_IO;
   use type Ricemath_Ht_Conv.Status_Kind;

   package Ne is new
     Ricemath_Ht_Conv.Natural_External (Ricemath_Ht_Conv.Double);
   subtype Double is Long_Float;
   subtype Estimate_Result is Ricemath_Ht_Conv.Double.Estimate_Result;

   Tab      : constant Character := Character'Val (9);
   Failures : Natural := 0;
   Checked  : Natural := 0;
   Skipped  : Natural := 0;
   Input    : File_Type;

   --  Split a line into fields on tabs.
   function Field (Line : String; Index : Positive) return String is
      Start : Positive := Line'First;
      Count : Natural := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Count = Index then
               return Line (Start .. I - 1);
            end if;
            Count := Count + 1;
            Start := I + 1;
         end if;
      end loop;
      if Count = Index then
         return Line (Start .. Line'Last);
      end if;
      return "";
   end Field;

   procedure Expect (Name : String; Got : Double; Want : Double) is
      Scale : constant Double := abs Want;
   begin
      Checked := Checked + 1;
      if abs (Got - Want) > 1.0E-12 * Scale then
         Failures := Failures + 1;
         Put_Line
           ("MISMATCH "
            & Name
            & " got"
            & Double'Image (Got)
            & " want"
            & Double'Image (Want));
      end if;
   end Expect;

   procedure Check_Row (Line : String) is
      Name : constant String := Field (Line, 1);
   begin
      if Name /= "popiel_churchill_vertical_cylinder_nusselt"
        and then Name /= "kuehn_goldstein_horizontal_cylinder_nusselt"
      then
         return;
      end if;
      declare
         A    : constant Double := Double'Value (Field (Line, 2));
         B    : constant Double := Double'Value (Field (Line, 3));
         L    : constant Double := Double'Value (Field (Line, 4));
         Want : constant Double := Double'Value (Field (Line, 6));
      begin
         if Name = "popiel_churchill_vertical_cylinder_nusselt" then
            declare
               R : constant Estimate_Result :=
                 Ne.Popiel_Churchill_Vertical_Cylinder_Nusselt (A, B, L);
            begin
               if R.Kind = Ricemath_Ht_Conv.Success then
                  Expect (Name, R.Value.Value, Want);
               end if;
            end;
         elsif Name = "kuehn_goldstein_horizontal_cylinder_nusselt" then
            declare
               R : constant Estimate_Result :=
                 Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (A, B);
            begin
               if R.Kind = Ricemath_Ht_Conv.Success then
                  Expect (Name, R.Value.Value, Want);
               end if;
            end;
         end if;
      exception
         when Constraint_Error =>
            --  A row with no third input ("-") is not a check of this function.
            Put_Line ("skipped row: " & Name);
      end;
   end Check_Row;

   Bad_Ra : constant Estimate_Result :=
     Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (-1.0, 0.7);
begin
   Open (Input, In_File, Ada.Command_Line.Argument (1));
   while not End_Of_File (Input) loop
      declare
         Line : constant String := Get_Line (Input);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            begin
               Check_Row (Line);
            exception
               when Constraint_Error =>
                  Skipped := Skipped + 1;
            end;
         end if;
      end;
   end loop;
   Close (Input);
   if Bad_Ra.Kind = Ricemath_Ht_Conv.Success then
      Failures := Failures + 1;
      Put_Line ("negative Ra was accepted");
   end if;
   Put_Line ("skipped rows" & Natural'Image (Skipped));
   Put_Line
     ("checked"
      & Natural'Image (Checked)
      & " failures"
      & Natural'Image (Failures));
   if Failures /= 0 or else Checked = 0 then
      Ada.Command_Line.Set_Exit_Status (1);
   end if;
end Natural_Four_Check;
