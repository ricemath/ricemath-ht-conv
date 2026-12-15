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
      function Scalar (Id : Natural; R : Real) return Estimate_Result;
      function Scalar (Id : Natural; R : Real) return Estimate_Result is
         V : constant Scalar_Result :=
           (if Id = 12
            then Unheated_Start_Laminar_Factor (R)
            else Unheated_Start_Turbulent_Factor (R));
      begin
         if V.Kind = Success then
            return (Success, 0, 0, (0, V.Value, ""));
         end if;
         return (Invalid_Input, V.Name_Length, V.Reason_Length, V.Fault);
      end Scalar;
      function F (Id : Natural; A : Args) return Estimate_Result
      is (case Id is
            when 0      => Hollands_Horizontal_Enclosure_Nusselt (A (1)),
            when 1      =>
              Globe_Dropkin_Horizontal_Enclosure_Nusselt (A (1), A (2)),
            when 2      =>
              Catton_Vertical_Enclosure_Nusselt (A (1), A (2), A (3)),
            when 3      =>
              Macgregor_Emery_Vertical_Enclosure_Nusselt (A (1), A (2), A (3)),
            when 4      => Flat_Plate_Laminar_Local_Nusselt (A (1), A (2)),
            when 5      => Flat_Plate_Laminar_Average_Nusselt (A (1), A (2)),
            when 6      => Flat_Plate_Turbulent_Local_Nusselt (A (1), A (2)),
            when 7      =>
              Flat_Plate_Mixed_Average_Nusselt (A (1), A (2), A (3)),
            when 8      =>
              Churchill_Ozoe_Flat_Plate_Local_Nusselt (A (1), A (2)),
            when 9      =>
              Flat_Plate_Laminar_Heat_Flux_Local_Nusselt (A (1), A (2)),
            when 10     =>
              Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt (A (1), A (2)),
            when 11     =>
              Churchill_Ozoe_Heat_Flux_Local_Nusselt (A (1), A (2)),
            when others => Scalar (Id, A (1)));
      function Y (Id : Natural; A : Args) return Real
      is (F (Id, A).Value.Value);
      T : Fixture_Reader.Table := Fixture_Reader.Read (Path);
      procedure Standard (Id : Natural);
      procedure Standard (Id : Natural) is
         function Eval (Variant : String; A : Args) return Estimate_Result;
         function Eval (Variant : String; A : Args) return Estimate_Result is
            pragma Unreferenced (Variant);
         begin
            return F (Id, A);
         end Eval;
         procedure Run is new Replay (Numbers, Args, Eval);
         R      : Fixture_Reader.Report;
         Errors : Fixture_Reader.Row;
         Counts : constant array (0 .. 8) of Natural :=
           [14, 35, 299, 131, 44, 44, 50, 162, 33];
      begin
         Run (T, Names.Element (Id), R, Errors);
         for E of Errors loop
            Assert (False, E);
         end loop;
         Assert
           ((if Id < 9 then R.Rows = Counts (Id) else R.Rows > 0),
            "fixture coverage");
      end Standard;
      procedure Extra_Rows;
      procedure Extra_Rows is
         Data : constant Fixture_Reader.Table := Fixture_Reader.Read (Extra);
      begin
         T.Rows.Clear;
         for V of Data.Rows loop
            declare
               N : Fixture_Reader.Row :=
                 [V (0), "", V (1), V (2), "-", "-", "-"];
            begin
               N.Append
                 ((if V (3) = "-"
                   then "-"
                   else "InvalidInput:" & V.Element (3)));
               for I in 4 .. 7 loop
                  N.Append (V.Element (I));
               end loop;
               N.Append ((if V (8) = "-" then "in" else V.Element (8)));
               N.Append (V.Element (9));
               N.Append ("-");
               T.Rows.Append (N);
               N.Replace_Element (8, V.Element (9));
               T.Rows.Append (N);
            end;
         end loop;
         for Id in 9 .. 13 loop
            Standard (Id);
         end loop;
      end Extra_Rows;
      type Grid is array (Positive range <>) of Real;
      procedure Near (A, B : Real; Tolerance : Real := 32.0 * Epsilon);
      procedure Near (A, B : Real; Tolerance : Real := 32.0 * Epsilon) is
      begin
         Assert (abs (A / B - 1.0) <= Tolerance, "scaling or limit");
      end Near;
      procedure Properties;
      procedure Properties is
         Previous : Real;
      begin
         for Ra of Grid'[0.0, 1000.0, 1708.0, Real'Adjacent (1708.0, 0.0)] loop
            Assert (Y (0, [Ra]) = 1.0, "conduction limit");
         end loop;
         for Ra of Grid'[3.0E5, 1.0E6, 1.0E7] loop
            Near (Y (1, [8.0 * Ra, 7.0]), 2.0 * Y (1, [Ra, 7.0]));
            Near (Y (3, [16.0 * Ra, 7.0, 20.0]), 2.0 * Y (3, [Ra, 7.0, 20.0]));
         end loop;
         for Id in 1 .. 3 loop
            Assert (F (Id, [0.0, 7.0, 20.0]).Kind = No_Value, "zero Rayleigh");
         end loop;
         for Re of Grid'[1.0E3, 1.0E4, 5.0E5] loop
            for Pr of Grid'[Real (Long_Float'(0.7)), 2.0, 60.0] loop
               Near (Y (5, [Re, Pr]), 2.0 * Y (4, [Re, Pr]));
            end loop;
         end loop;
         Near (Y (7, [5.0E5, 2.0, 5.0E5]), Y (5, [5.0E5, 2.0]));
         Near
           (Y (6, [1.0E7, 2.0]) / Y (6, [1.0E6, 2.0]),
            Fn."**" (10.0, Real (Long_Float'(0.8))));
         Near
           (Y (8, [1.0E4, 1.0E4]) / Y (4, [1.0E4, 1.0E4]),
            Real (Long_Float'(0.3387 / 0.332)),
            1.0E-3);
         Assert
           (F (7, [1.0E4, 1.0, 5.0E5]).Kind = No_Value, "below transition");
         for Id in 12 .. 13 loop
            Assert (Y (Id, [0.0]) = 1.0, "unheated zero");
            Assert
              (Y (Id, [Real'Adjacent (1.0, 0.0)]) > 1.0, "last valid ratio");
            Previous := 1.0;
            for R of
              Grid'
                [1.0E-6,
                 Real (Long_Float'(0.1)),
                 0.5,
                 Real (Long_Float'(0.9)),
                 Real (Long_Float'(0.999))]
            loop
               Assert (Y (Id, [R]) > Previous, "rising factor");
               Previous := Y (Id, [R]);
            end loop;
         end loop;
         Assert (F (7, [-1.0, Nan, 0.0]).Fault.Name = "re", "first re");
         Assert (F (7, [5.0E5, Nan, 0.0]).Fault.Name = "pr", "first pr");
         Assert (F (7, [5.0E5, 1.0, 0.0]).Fault.Name = "re_c", "first re_c");
         Assert
           (F (9, [5.0E5, 0.1]).Value.Out_Of_Range = "re", "strict bound");
         for Re of Grid'[1.0E3, 1.0E5] loop
            for Pr of Grid'[Real (Long_Float'(0.7)), 7.0, 100.0] loop
               Near
                 (Y (9, [Re, Pr]) / Y (4, [Re, Pr]),
                  Real (Long_Float'(0.453 / 0.332)),
                  8.0 * Epsilon);
            end loop;
            for Pr of Grid'[1.0, 3.0, 10.0, 30.0, 100.0] loop
               Near (Y (11, [Re, Pr]), Y (9, [Re, Pr]), 0.025);
            end loop;
         end loop;
      end Properties;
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
      Properties;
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
