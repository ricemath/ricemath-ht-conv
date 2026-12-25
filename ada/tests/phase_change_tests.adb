with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Phase_Change;

--  Given the generated phase change references, when either precision runs,
--  then nine functions meet the Rust bounds and reject one invalid input,
--  and the constant is pi/24.

procedure Phase_Change_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   generic
      with package Numbers is new Numerics (<>);
   procedure Check;
   procedure Check is
      use Numbers;
      package P is new Ricemath_Ht_Conv.Phase_Change (Numbers);
      use P;
      T     : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("tests/data/phase_change/phase_change.tsv");
      function Num (S : String) return Real_Type
      is (Real_Type (Fixture_Reader.Number (S)));
      Count : Natural := 0;
   begin
      for Row of T.Rows loop
         declare
            Name     : constant String := Row (0);
            F        : constant Saturation :=
              (Num (Row (1)),
               Num (Row (2)),
               Num (Row (3)),
               Num (Row (4)),
               Num (Row (5)),
               Num (Row (6)),
               Num (Row (7)));
            G        : constant Real_Type := Num (Row (8));
            A        : constant Real_Type := Num (Row (9));
            B        : constant Real_Type := Num (Row (10));
            C        : constant Real_Type := Num (Row (11));
            Expected : constant Real_Type := Num (Row (12));
            K        : constant Real_Type := Num (Row (13));
            function Call (Sign : Real_Type) return Estimate_Result;
            --  Bad is 1 for the table values, -1 for one invalid input.
            function Call (Sign : Real_Type) return Estimate_Result is
            begin
               if Name = "rohsenow_heat_flux" then
                  return Rohsenow_Heat_Flux (F, G * Sign, A, B, C);
               elsif Name = "rohsenow_excess_temperature" then
                  return Rohsenow_Excess_Temperature (F, G * Sign, A, B, C);
               elsif Name = "zuber_critical_heat_flux" then
                  return Zuber_Critical_Heat_Flux (F, G * Sign, A);
               elsif Name = "nusselt_film_thickness" then
                  return Nusselt_Film_Thickness (F, G * Sign, A, B);
               elsif Name = "nusselt_film_local_coefficient" then
                  return Nusselt_Film_Local_Coefficient (F, G * Sign, A, B);
               elsif Name = "nusselt_film_condensation_plate" then
                  return Nusselt_Film_Condensation_Plate (F, G * Sign, A, B);
               elsif Name = "condensate_flow_per_width" then
                  return
                    Condensate_Flow_Per_Width (A * Sign, B, C, F.Latent_Heat);
               elsif Name = "film_reynolds_number" then
                  return Film_Reynolds_Number (A * Sign, F.Liquid_Viscosity);
               end if;
               Assert (Name = "inclined_plate_gravity", "known name " & Name);
               return Inclined_Plate_Gravity (G * Sign, A);
            end Call;
         begin
            if Name = "zuber_large_plate_constant" then
               Assert
                 (abs (Zuber_Large_Plate_Constant - Expected)
                  <= K * Epsilon * abs Expected,
                  "zuber constant");
            else
               declare
                  R : constant Estimate_Result := Call (1.0);
               begin
                  Assert (R.Kind = Success, Name);
                  Assert
                    (abs (R.Value.Value - Expected)
                     <= K * Epsilon * abs Expected,
                     Name);
               end;
               Assert (Call (-1.0).Kind = Invalid_Input, "invalid " & Name);
            end if;
            Count := Count + 1;
         end;
      end loop;
      Assert (Count >= 90, "phase change reference coverage" & Count'Image);
      Assert
        (Film_Reynolds_Number (20.0, 0.25).Value.Out_Of_Range
         = "film_reynolds_number",
         "wave flag");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check;
   Single_Check;
end Phase_Change_Tests;
