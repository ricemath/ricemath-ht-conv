with AUnit.Assertions;
with Ada.Numerics.Generic_Elementary_Functions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Enclosure;
with Ricemath_Ht_Conv.Flat_Plate;

procedure Plate_Enclosure_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names     : constant Fixture_Reader.Row :=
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
   Reference : array (0 .. 13, 1 .. 3) of Long_Float;
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path, Extra : String);
   procedure Check (Path, Extra : String) is
      use Numbers;
      subtype Real is Real_Type;
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      type Args is array (Positive range <>) of Real;
      package Enc is new Ricemath_Ht_Conv.Enclosure (Numbers);
      package Plate is new Ricemath_Ht_Conv.Flat_Plate (Numbers);
      use Enc;
      use Plate;
      function F (Id : Natural; A : Args) return Estimate_Result;
      function F (Id : Natural; A : Args) return Estimate_Result is
      begin
         case Id is
            when 0      =>
               return Hollands_Horizontal_Enclosure_Nusselt (A (1));

            when 1      =>
               return
                 Globe_Dropkin_Horizontal_Enclosure_Nusselt (A (1), A (2));

            when 2      =>
               return Catton_Vertical_Enclosure_Nusselt (A (1), A (2), A (3));

            when 3      =>
               return
                 Macgregor_Emery_Vertical_Enclosure_Nusselt
                   (A (1), A (2), A (3));

            when 4      =>
               return Flat_Plate_Laminar_Local_Nusselt (A (1), A (2));

            when 5      =>
               return Flat_Plate_Laminar_Average_Nusselt (A (1), A (2));

            when 6      =>
               return Flat_Plate_Turbulent_Local_Nusselt (A (1), A (2));

            when 7      =>
               return Flat_Plate_Mixed_Average_Nusselt (A (1), A (2), A (3));

            when 8      =>
               return Churchill_Ozoe_Flat_Plate_Local_Nusselt (A (1), A (2));

            when 9      =>
               return
                 Flat_Plate_Laminar_Heat_Flux_Local_Nusselt (A (1), A (2));

            when 10     =>
               return
                 Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt (A (1), A (2));

            when 11     =>
               return Churchill_Ozoe_Heat_Flux_Local_Nusselt (A (1), A (2));

            when others =>
               declare
                  R : constant Scalar_Result :=
                    (if Id = 12
                     then Unheated_Start_Laminar_Factor (A (1))
                     else Unheated_Start_Turbulent_Factor (A (1)));
               begin
                  case R.Kind is
                     when Success       =>
                        return (Success, 0, 0, (0, R.Value, ""));

                     when Invalid_Input =>
                        return
                          (Invalid_Input,
                           R.Name_Length,
                           R.Reason_Length,
                           R.Fault);

                     when No_Value      =>
                        return (No_Value, 0, R.Reason_Length, R.Fault);

                     when Out_Of_Range  =>
                        return (Out_Of_Range, R.Name_Length, 0, R.Fault);
                  end case;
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
           [[14, 3, 2, 0],
            [35, 11, 12, 0],
            [299, 59, 174, 0],
            [131, 31, 82, 0],
            [44, 8, 20, 24],
            [44, 8, 20, 24],
            [50, 8, 30, 0],
            [162, 57, 71, 0],
            [33, 8, 14, 25]];
         R      : Fixture_Reader.Report;
         Errors : Fixture_Reader.Row;
      begin
         Run (T, Names.Element (Id), R, Errors);
         for E of Errors loop
            Assert (False, E);
         end loop;
         Assert
           (R.Rows = Counts (Id, 1)
            and R.Error_Rows = Counts (Id, 2)
            and R.Flagged_Rows = Counts (Id, 3)
            and R.X_Rows = Counts (Id, 4),
            Names.Element (Id) & " coverage");
      end Standard;
      procedure Extra_Rows;
      procedure Extra_Rows is
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read (Extra);
         Seen : Natural := 0;
      begin
         for Row of Data.Rows loop
            declare
               Id : Natural := 9;
               A  : constant Args :=
                 [Real (Fixture_Reader.Number (Row.Element (1))),
                  (if Row.Element (2) = "-"
                   then 1.0
                   else Real (Fixture_Reader.Number (Row.Element (2))))];
            begin
               while Id < 13 and then Names.Element (Id) /= Row.Element (0)
               loop
                  Id := Id + 1;
               end loop;
               Assert
                 (Names.Element (Id) = Row.Element (0),
                  "known extra function");
               declare
                  Got : constant Estimate_Result := F (Id, A);
               begin
                  if Row.Element (3) /= "-" then
                     Assert
                       (Got.Kind = Invalid_Input
                        and then Got.Fault.Name = Row.Element (3),
                        "extra error kind and name");
                  else
                     Assert
                       (Got.Kind = Success, "extra value " & Row.Element (0));
                     declare
                        V     : constant Real := Got.Value.Value;
                        Bound : constant Real :=
                          Real (Fixture_Reader.Number (Row.Element (7)))
                          * Epsilon
                          * Real (Fixture_Reader.Number (Row.Element (6)));
                     begin
                        Assert
                          (abs (V
                                - Real
                                    (Fixture_Reader.Number (Row.Element (4))))
                           <= Bound,
                           "extra route O " & Row.Element (0));
                        Assert
                          (abs (V
                                - Real
                                    (Fixture_Reader.Number (Row.Element (9))))
                           <= Bound,
                           "extra route X " & Row.Element (0));
                        Assert
                          (Got.Value.Out_Of_Range
                           = (if Row.Element (8) = "-"
                              then ""
                              else Row.Element (8)),
                           "extra range " & Row.Element (0));
                     end;
                  end if;
               end;
            end;
            Seen := Seen + 1;
         end loop;
         Assert (Seen >= 150, "extra fixture coverage");
      end Extra_Rows;
      type Grid is array (Positive range <>) of Real;
      procedure Enclosure_Properties;
      procedure Enclosure_Properties is
      begin
         for Ra of Grid'[0.0, 1000.0, 1708.0, Real'Adjacent (1708.0, 0.0)] loop
            Assert (Y (0, [Ra]) = 1.0, "conduction limit");
         end loop;
         for Ra of Grid'[3.0E5, 1.0E6, 1.0E7] loop
            Assert
              (abs (Y (1, [8.0 * Ra, 7.0]) / Y (1, [Ra, 7.0]) / 2.0 - 1.0)
               <= 32.0 * Epsilon,
               "cube root scaling");
            Assert
              (abs (Y (3, [16.0 * Ra, 7.0, 20.0])
                    / Y (3, [Ra, 7.0, 20.0])
                    / 2.0
                    - 1.0)
               <= 32.0 * Epsilon,
               "quarter root scaling");
         end loop;
         for Id in 1 .. 3 loop
            Assert (F (Id, [0.0, 7.0, 20.0]).Kind = No_Value, "zero Rayleigh");
         end loop;
      end Enclosure_Properties;
      procedure Plate_Properties;
      procedure Plate_Properties is
      begin
         for Re of Grid'[1.0E3, 1.0E5, 5.0E5] loop
            for Pr of Grid'[Real (Long_Float'(0.7)), 2.0, 60.0] loop
               Assert
                 (abs (Y (5, [Re, Pr]) / Y (4, [Re, Pr]) - 2.0)
                  <= 32.0 * Epsilon,
                  "mean twice local");
            end loop;
         end loop;
         Assert
           (Y (7, [5.0E5, 2.0, 5.0E5]) = Y (5, [5.0E5, 2.0]),
            "transition equals laminar mean");
         Assert
           (abs (Y (6, [1.0E7, 2.0])
                 / Y (6, [1.0E6, 2.0])
                 / Fn."**" (10.0, Real (Long_Float'(0.8)))
                 - 1.0)
            <= 32.0 * Epsilon,
            "turbulent scaling");
         Assert
           (abs (Y (8, [1.0E4, 1.0E4])
                 / Y (4, [1.0E4, 1.0E4])
                 / Real (Long_Float'(0.3387 / 0.332))
                 - 1.0)
            < 1.0E-3,
            "large Prandtl limit");
         Assert
           (F (7, [1.0E4, 1.0, 5.0E5]).Kind = No_Value,
            "far below transition");
      end Plate_Properties;
      procedure Factor_Properties;
      procedure Factor_Properties is
         Previous : array (12 .. 13) of Real := [1.0, 1.0];
      begin
         for Id in 12 .. 13 loop
            Assert (Y (Id, [0.0]) = 1.0, "unheated zero");
            Assert
              (Y (Id, [Real'Adjacent (1.0, 0.0)]) > 1.0,
               "last valid unheated ratio");
         end loop;
         for R of
           Grid'
             [1.0E-6,
              Real (Long_Float'(0.1)),
              0.5,
              Real (Long_Float'(0.9)),
              Real (Long_Float'(0.999))]
         loop
            for Id in 12 .. 13 loop
               Assert (Y (Id, [R]) > Previous (Id), "rising factor");
               Previous (Id) := Y (Id, [R]);
            end loop;
         end loop;
      end Factor_Properties;
      procedure Errors_And_Flux;
      procedure Errors_And_Flux is
      begin
         Assert (F (7, [-1.0, Nan, 0.0]).Fault.Name = "re", "first re");
         Assert (F (7, [5.0E5, Nan, 0.0]).Fault.Name = "pr", "first pr");
         Assert (F (7, [5.0E5, 1.0, 0.0]).Fault.Name = "re_c", "first re_c");
         Assert
           (F (9, [5.0E5, 0.1]).Value.Out_Of_Range = "re",
            "strict heat flux bound overrides pr");
         for Re of Grid'[1.0E3, 1.0E5] loop
            for Pr of Grid'[Real (Long_Float'(0.7)), 7.0, 100.0] loop
               Assert
                 (abs (Y (9, [Re, Pr])
                       / Y (4, [Re, Pr])
                       / Real (Long_Float'(0.453 / 0.332))
                       - 1.0)
                  <= 8.0 * Epsilon,
                  "heat flux ratio");
            end loop;
            for Pr of Grid'[1.0, 3.0, 10.0, 30.0, 100.0] loop
               Assert
                 (abs (Y (11, [Re, Pr]) / Y (9, [Re, Pr]) - 1.0) < 0.025,
                  "heat flux forms agree");
            end loop;
         end loop;
      end Errors_And_Flux;
      procedure Cross_Precision;
      procedure Cross_Precision is
         type Samples is array (1 .. 3, 1 .. 3) of Float;
         Enclosures : constant Samples :=
           [[1000.0, 0.7, 1.5], [1.0E6, 7.0, 2.0], [1.0E7, 100.0, 20.0]];
         Plates     : constant Samples :=
           [[5.0E5, 0.7, 5.0E5], [2.0E6, 7.0, 3.0E5], [1.0E5, 100.0, 1.0E5]];
         A          : Args (1 .. 3);
         V          : Long_Float;
      begin
         for Id in 0 .. 13 loop
            for I in 1 .. 3 loop
               for J in 1 .. 3 loop
                  A (J) :=
                    Real
                      ((if Id < 4 then Enclosures (I, J) else Plates (I, J)));
               end loop;
               if Id >= 12 then
                  A (1) := Real (Float (I) / 4.0);
               end if;
               V := Long_Float (Y (Id, A));
               if Mantissa_Digits = 53 then
                  Reference (Id, I) := V;
               else
                  Assert
                    (abs (V - Reference (Id, I))
                     <= 32.0 * Long_Float (Epsilon) * Reference (Id, I),
                     "f32 agrees with f64 " & Names.Element (Id));
               end if;
            end loop;
         end loop;
      end Cross_Precision;
   begin
      for Id in 0 .. 8 loop
         Standard (Id);
      end loop;
      Extra_Rows;
      Enclosure_Properties;
      Plate_Properties;
      Factor_Properties;
      Errors_And_Flux;
      Cross_Precision;
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check
     ("tests/fixtures/values.tsv", "tests/data/heat_flux_plate.tsv");
   Single_Check
     ("tests/fixtures/values_f32.tsv", "tests/data/heat_flux_plate_f32.tsv");
end Plate_Enclosure_Tests;
