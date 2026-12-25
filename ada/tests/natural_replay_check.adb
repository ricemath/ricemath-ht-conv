--  Replay check for the four natural-convection functions added to Ada
--  (Kuehn-Goldstein, Popiel-Churchill, Richardson, mixed convection), with
--  their uncertainty forms: an exact input gives the plain value, and one
--  invalid input gives Invalid_Input. Exit status 1 on any failure.

with Ada.Text_IO;
with Ada.Command_Line;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Natural_External;

procedure Natural_Replay_Check is
   use Ada.Text_IO;
   use type Ricemath_Ht_Conv.Status_Kind;

   package Ne is new
     Ricemath_Ht_Conv.Natural_External (Ricemath_Ht_Conv.Double);
   subtype Double is Long_Float;
   subtype Estimate_Result is Ricemath_Ht_Conv.Double.Estimate_Result;

   Failures : Natural := 0;

   procedure Check (Name : String; Ok : Boolean) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Put_Line ("FAIL " & Name);
      end if;
   end Check;

   Rel : constant Double := 1.0E-12;

   function Close (A, B : Double) return Boolean
   is (abs (A - B) <= Rel * (abs B + 1.0));

   Ra : constant Double := 1.0E6;
   Pr : constant Double := 0.7;
   LD : constant Double := 5.0;
begin
   --  Kuehn-Goldstein: exact inputs give the plain value.
   declare
      P : constant Estimate_Result :=
        Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (Ra, Pr);
      U : constant Ne.U.Result :=
        Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
          (Ne.U.Exact (Ra), Ne.U.Exact (Pr));
   begin
      Check ("kuehn plain ok", P.Kind = Ricemath_Ht_Conv.Success);
      Check ("kuehn uncertain ok", U.Kind = Ricemath_Ht_Conv.Success);
      Check ("kuehn value", Close (U.Value, P.Value.Value));
   end;

   --  Kuehn-Goldstein: invalid Ra.
   declare
      B : constant Estimate_Result :=
        Ne.Kuehn_Goldstein_Horizontal_Cylinder_Nusselt (-1.0, Pr);
   begin
      Check ("kuehn invalid", B.Kind = Ricemath_Ht_Conv.Invalid_Input);
   end;

   --  Popiel-Churchill: exact inputs give the plain value.
   declare
      P : constant Estimate_Result :=
        Ne.Popiel_Churchill_Vertical_Cylinder_Nusselt (Ra, Pr, LD);
      U : constant Ne.U.Result :=
        Ne.Popiel_Churchill_Vertical_Cylinder_Nusselt
          (Ne.U.Exact (Ra), Ne.U.Exact (Pr), Ne.U.Exact (LD));
   begin
      Check ("popiel plain ok", P.Kind = Ricemath_Ht_Conv.Success);
      Check ("popiel uncertain ok", U.Kind = Ricemath_Ht_Conv.Success);
      Check ("popiel value", Close (U.Value, P.Value.Value));
   end;

   --  Popiel-Churchill: invalid L/D.
   declare
      B : constant Estimate_Result :=
        Ne.Popiel_Churchill_Vertical_Cylinder_Nusselt (Ra, Pr, -1.0);
   begin
      Check ("popiel invalid", B.Kind = Ricemath_Ht_Conv.Invalid_Input);
   end;

   --  Richardson with uncertainty: value equals the plain value.
   declare
      P : constant Estimate_Result := Ne.Richardson_Number (4.0, 2.0);
      U : constant Ne.U.Result :=
        Ne.Richardson_Number (Ne.U.Exact (4.0), Ne.U.Exact (2.0));
   begin
      Check ("richardson uncertain value", Close (U.Value, P.Value.Value));
   end;

   --  Mixed convection with uncertainty: value equals the plain value.
   declare
      P : constant Estimate_Result :=
        Ne.Mixed_Convection_Nusselt (10.0, 20.0, 3.5, True);
      U : constant Ne.U.Result :=
        Ne.Mixed_Convection_Nusselt
          (Ne.U.Exact (10.0), Ne.U.Exact (20.0), Ne.U.Exact (3.5), True);
   begin
      Check ("mixed uncertain value", Close (U.Value, P.Value.Value));
   end;

   --  Richardson: invalid Re.
   declare
      B : constant Estimate_Result := Ne.Richardson_Number (4.0, 0.0);
   begin
      Check ("richardson invalid", B.Kind = Ricemath_Ht_Conv.Invalid_Input);
   end;

   if Failures = 0 then
      Put_Line ("NATURAL REPLAY OK");
   else
      Put_Line ("NATURAL REPLAY FAILURES:" & Natural'Image (Failures));
      Ada.Command_Line.Set_Exit_Status (1);
   end if;
end Natural_Replay_Check;
