with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Enclosure;
with Ricemath_Ht_Conv.Flat_Plate;

procedure Plate_Enclosure_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names : constant Fixture_Reader.Row :=
     ["hollands_horizontal_enclosure_nusselt",
      "globe_dropkin_horizontal_enclosure_nusselt",
      "catton_vertical_enclosure_nusselt",
      "macgregor_emery_vertical_enclosure_nusselt",
      "flat_plate_laminar_local_nusselt",
      "flat_plate_laminar_average_nusselt",
      "flat_plate_turbulent_local_nusselt",
      "flat_plate_mixed_average_nusselt",
      "churchill_ozoe_flat_plate_local_nusselt",
      "flat_plate_laminar_heat_flux_local_nusselt",
      "flat_plate_turbulent_heat_flux_local_nusselt",
      "churchill_ozoe_heat_flux_local_nusselt",
      "unheated_start_laminar_factor",
      "unheated_start_turbulent_factor"];
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path, Extra : String);
   procedure Check (Path, Extra : String) is
      use Numbers;
      subtype Real is Real_Type;
      type Args is array (Positive range <>) of Real;
      package Enc is new Ricemath_Ht_Conv.Enclosure (Numbers);
      package Plate is new Ricemath_Ht_Conv.Flat_Plate (Numbers);
      use Enc;
      use Plate;
      function F (Id : Natural; A : Args) return Estimate_Result;
      function F (Id : Natural; A : Args) return Estimate_Result is
      begin
         case Id is
            when 0 => return Hollands_Horizontal_Enclosure_Nusselt (A (1));
            when 1 => return Globe_Dropkin_Horizontal_Enclosure_Nusselt
              (A (1), A (2));
            when 2 => return Catton_Vertical_Enclosure_Nusselt
              (A (1), A (2), A (3));
            when 3 => return Macgregor_Emery_Vertical_Enclosure_Nusselt
              (A (1), A (2), A (3));
            when 4 => return Flat_Plate_Laminar_Local_Nusselt (A (1), A (2));
            when 5 => return Flat_Plate_Laminar_Average_Nusselt
              (A (1), A (2));
            when 6 => return Flat_Plate_Turbulent_Local_Nusselt
              (A (1), A (2));
            when 7 => return Flat_Plate_Mixed_Average_Nusselt
              (A (1), A (2), A (3));
            when 8 => return Churchill_Ozoe_Flat_Plate_Local_Nusselt
              (A (1), A (2));
            when 9 => return Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
              (A (1), A (2));
            when 10 => return Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
              (A (1), A (2));
            when 11 => return Churchill_Ozoe_Heat_Flux_Local_Nusselt
              (A (1), A (2));
            when others =>
               declare
                  R : constant Scalar_Result :=
                    (if Id = 12 then Unheated_Start_Laminar_Factor (A (1))
                     else Unheated_Start_Turbulent_Factor (A (1)));
               begin
                  return (if R.Kind = Success
                    then (Success, 0, 0, (0, R.Value, ""))
                    else (R.Kind, R.Name_Length, R.Reason_Length, R.Fault));
               end;
         end case;
      end F;
      function Y (Id : Natural; A : Args) return Real
      is (F (Id, A).Value.Value);
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      procedure Standard (Id : Natural);
      procedure Standard (Id : Natural) is
         function Eval (Variant : String; A : Args) return Estimate_Result;
         function Eval (Variant : String; A : Args) return Estimate_Result is
            pragma Unreferenced (Variant);
         begin
            return F (Id, A);
         end Eval;
         procedure Run is new Replay (Numbers, Args, Eval);
         Counts : constant array (0 .. 8, 1 .. 4) of Natural :=
           [[14, 3, 2, 0], [35, 11, 12, 0], [299, 59, 174, 0],
            [131, 31, 82, 0], [44, 8, 20, 24], [44, 8, 20, 24],
            [50, 8, 30, 0], [162, 57, 71, 0], [33, 8, 14, 25]];
         R : Fixture_Reader.Report;
         Errors : Fixture_Reader.Row;
      begin
         Run (T, Names (Id), R, Errors);
         for E of Errors loop
            Assert (False, E);
         end loop;
         Assert (R.Rows = Counts (Id, 1)
           and R.Error_Rows = Counts (Id, 2)
           and R.Flagged_Rows = Counts (Id, 3)
           and R.X_Rows = Counts (Id, 4), Names (Id) & " coverage");
      end Standard;
   begin
      for Id in 0 .. 8 loop
         Standard (Id);
      end loop;
      Assert (Extra'Length > 0, "extra fixture path");
      Assert (Y (0, [0.0]) = 1.0, "conduction");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Single_Check ("tests/fixtures/values_f32.tsv",
                 "tests/data/heat_flux_plate_f32.tsv");
   Double_Check ("tests/fixtures/values.tsv",
                 "tests/data/heat_flux_plate.tsv");
end Plate_Enclosure_Tests;
