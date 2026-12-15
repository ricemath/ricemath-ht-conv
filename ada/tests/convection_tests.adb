with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Annulus;
with Ricemath_Ht_Conv.Cylinder_Sphere;
with Ricemath_Ht_Conv.Enclosure;
with Ricemath_Ht_Conv.Flat_Plate;
with Ricemath_Ht_Conv.Correlation;
with Ada.Numerics.Generic_Elementary_Functions;

procedure Convection_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names     : constant Fixture_Reader.Field_Vectors.Vector :=
     ["concentric_cylinders_conductivity_ratio",
      "concentric_spheres_conductivity_ratio",
      "churchill_bernstein_cylinder_nusselt",
      "zukauskas_cylinder_nusselt",
      "whitaker_sphere_nusselt",
      "fand_cylinder_nusselt",
      "perkins_leppert_cylinder_nusselt",
      "sanitjai_goldstein_cylinder_nusselt",
      "hollands_horizontal_enclosure_nusselt",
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
   Reference : array (8 .. 16, 1 .. 3) of Long_Float;
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path, Extra, Flux : String);
   procedure Check (Path, Extra, Flux : String) is
      use Numbers;
      subtype Real is Real_Type;
      type Args is array (Positive range <>) of Real;
      package Ann is new Ricemath_Ht_Conv.Annulus (Numbers);
      package Cyl is new Ricemath_Ht_Conv.Cylinder_Sphere (Numbers);
      function C (V : Long_Float) return Real
      is (Real (V));
      package Enc is new Ricemath_Ht_Conv.Enclosure (Numbers);
      package Plate is new Ricemath_Ht_Conv.Flat_Plate (Numbers);
      package Core is new Ricemath_Ht_Conv.Correlation (Numbers);
      use Enc;
      use Plate;
      function Lift (V : Scalar_Result) return Estimate_Result
      is (if V.Kind = Success
          then (Success, 0, 0, (0, V.Value, ""))
          elsif V.Kind = No_Value
          then (No_Value, V.Name_Length, V.Reason_Length, V.Fault)
          else (Invalid_Input, V.Name_Length, V.Reason_Length, V.Fault));
      function F (Id : Natural; A : Args) return Estimate_Result
      is (case Id is
            when 0      =>
              Ann.Concentric_Cylinders_Conductivity_Ratio
                (A (1), A (2), A (3)),
            when 1      =>
              Ann.Concentric_Spheres_Conductivity_Ratio (A (1), A (2), A (3)),
            when 2      =>
              Cyl.Churchill_Bernstein_Cylinder_Nusselt (A (1), A (2)),
            when 3      =>
              Cyl.Zukauskas_Cylinder_Nusselt (A (1), A (2), A (3)),
            when 4      => Cyl.Whitaker_Sphere_Nusselt (A (1), A (2), A (3)),
            when 5      => Cyl.Fand_Cylinder_Nusselt (A (1), A (2)),
            when 6      =>
              Cyl.Perkins_Leppert_Cylinder_Nusselt (A (1), A (2), A (3)),
            when 7      =>
              Cyl.Sanitjai_Goldstein_Cylinder_Nusselt (A (1), A (2)),
            when 8      => Hollands_Horizontal_Enclosure_Nusselt (A (1)),
            when 9      =>
              Globe_Dropkin_Horizontal_Enclosure_Nusselt (A (1), A (2)),
            when 10     =>
              Catton_Vertical_Enclosure_Nusselt (A (1), A (2), A (3)),
            when 11     =>
              Macgregor_Emery_Vertical_Enclosure_Nusselt (A (1), A (2), A (3)),
            when 12     => Flat_Plate_Laminar_Local_Nusselt (A (1), A (2)),
            when 13     => Flat_Plate_Laminar_Average_Nusselt (A (1), A (2)),
            when 14     => Flat_Plate_Turbulent_Local_Nusselt (A (1), A (2)),
            when 15     =>
              Flat_Plate_Mixed_Average_Nusselt (A (1), A (2), A (3)),
            when 16     =>
              Churchill_Ozoe_Flat_Plate_Local_Nusselt (A (1), A (2)),
            when 17     =>
              Flat_Plate_Laminar_Heat_Flux_Local_Nusselt (A (1), A (2)),
            when 18     =>
              Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt (A (1), A (2)),
            when 19     =>
              Churchill_Ozoe_Heat_Flux_Local_Nusselt (A (1), A (2)),
            when 20     => Lift (Unheated_Start_Laminar_Factor (A (1))),
            when others => Lift (Unheated_Start_Turbulent_Factor (A (1))));

      function Y (Id : Natural; A : Args) return Real
      is (F (Id, A).Value.Value);
      Seen       : Natural := 0;
      Counts     : constant array (0 .. 4) of Natural :=
        [151, 151, 53, 194, 132];
      New_Counts : constant array (8 .. 16) of Natural :=
        [14, 35, 299, 131, 44, 44, 50, 162, 33];
      procedure Standard (Id : Natural);
      procedure Standard (Id : Natural) is
         function Eval (Variant : String; A : Args) return Estimate_Result;
         function Eval (Variant : String; A : Args) return Estimate_Result is
            pragma Unreferenced (Variant);
         begin
            return F (Id, A);
         end Eval;
         procedure Run is new Replay (Numbers, Args, Eval);

         T      : Fixture_Reader.Table := Fixture_Reader.Read (Path);
         R      : Fixture_Reader.Report;
         Errors : Fixture_Reader.Row;
         Data   : Fixture_Reader.Table;
         Norm   : Fixture_Reader.Row;
      begin
         if Id in 5 .. 7 or Id >= 17 then
            Data := Fixture_Reader.Read ((if Id < 8 then Extra else Flux));
            if Id < 8 then
               Data.Rows.Prepend (Data.Columns);
            end if;
            T.Rows.Clear;
            for V of Data.Rows loop
               Norm := [V (0), "", V (1), V (2), V (3), V (1), V (1)];
               Norm.Append
                 ((if V ((if Id < 8 then 7 else 3)) = "-"
                   then "-"
                   else
                     "InvalidInput:" & V.Element ((if Id < 8 then 7 else 3))));
               Norm.Append (V.Element (4), 2);
               Norm.Append (V.Element ((if Id < 8 then 4 else 6)));
               Norm.Append (V.Element ((if Id < 8 then 6 else 7)));
               Norm.Append ((if V (8) = "-" then "in" else V.Element (8)));
               Norm.Append
                 ((if Id >= 17
                   then V.Element (9)
                   elsif Mantissa_Digits = 53
                   then V.Element (5)
                   else "-"));
               Norm.Append ("-");
               if Id >= 17 then
                  Norm.Replace_Element (4, "-");
               end if;
               T.Rows.Append (Norm);
               if Id >= 17 then
                  Norm.Replace_Element (8, V.Element (9));
                  T.Rows.Append (Norm);
               end if;
            end loop;
         end if;
         Run (T, Names (Id), R, Errors);
         Assert (Errors.Is_Empty, Names.Element (Id));
         Assert
           ((if Id in 5 .. 7
             then R.Rows > 30
             elsif Id >= 17
             then R.Rows > 0
             else R.Rows = (if Id < 5 then Counts (Id) else New_Counts (Id))),
            "fixture coverage");
         if Id in 5 .. 7 then
            Seen := Seen + R.Rows - R.Error_Rows;
         end if;
      end Standard;
      package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
      procedure Near (A, B : Real; Tolerance : Real := 32.0 * Epsilon);
      procedure Near (A, B : Real; Tolerance : Real := 32.0 * Epsilon) is
      begin
         Assert (abs (A / B - 1.0) <= Tolerance, "scaling or limit");
      end Near;
      procedure Properties;
      procedure Properties is
         Previous : Real;
      begin
         for Ra of Args'[0.0, 1000.0, 1708.0, Real'Adjacent (1708.0, 0.0)] loop
            Assert (Y (8, [Ra]) = 1.0, "conduction limit");
         end loop;
         Assert
           (F (9, [Max, 1.0]).Kind = Success,
            "finite maximum Rayleigh has a positive cube-root result");
         for Ra of Args'[3.0E5, 1.0E6, 1.0E7] loop
            Near (Y (9, [8.0 * Ra, 7.0]), 2.0 * Y (9, [Ra, 7.0]));
            Near
              (Y (11, [16.0 * Ra, 7.0, 20.0]), 2.0 * Y (11, [Ra, 7.0, 20.0]));
         end loop;
         for Id in 9 .. 11 loop
            Assert (F (Id, [0.0, 7.0, 20.0]).Kind = No_Value, "zero Rayleigh");
         end loop;
         for Re of Args'[1.0E3, 1.0E4, 5.0E5] loop
            for Pr of Args'[C (0.7), 2.0, 60.0] loop
               Near (Y (13, [Re, Pr]), 2.0 * Y (12, [Re, Pr]));
            end loop;
         end loop;
         Near (Y (15, [5.0E5, 2.0, 5.0E5]), Y (13, [5.0E5, 2.0]));
         Near
           (Y (14, [1.0E7, 2.0]) / Y (14, [1.0E6, 2.0]),
            Fn."**" (10.0, C (0.8)));
         Near
           (Y (16, [1.0E4, 1.0E4]) / Y (12, [1.0E4, 1.0E4]),
            C (0.3387 / 0.332),
            1.0E-3);
         Assert
           (F (15, [1.0E4, 1.0, 5.0E5]).Kind = No_Value, "below transition");
         Assert
           (Lift (Core.Factor (0.5, Long_Float'Model_Small, 1.0)).Kind
            = No_Value,
            "factor rejects zero and preserves error kind");
         for Id in 20 .. 21 loop
            Assert (Y (Id, [0.0]) = 1.0, "unheated zero");
            Assert
              (Y (Id, [Real'Adjacent (1.0, 0.0)]) > 1.0, "last valid ratio");
            Previous := 1.0;
            for R of Args'[1.0E-6, C (0.1), 0.5, C (0.9), C (0.999)] loop
               Assert (Y (Id, [R]) > Previous, "rising factor");
               Previous := Y (Id, [R]);
            end loop;
         end loop;
         Assert
           (F (15, [-1.0, Nan, 0.0]).Fault.Name = "re"
            and F (15, [5.0E5, Nan, 0.0]).Fault.Name = "pr"
            and F (15, [5.0E5, 1.0, 0.0]).Fault.Name = "re_c"
            and F (17, [5.0E5, 0.1]).Value.Out_Of_Range = "re",
            "input order");
         for Re of Args'[1.0E3, 1.0E5] loop
            for Pr of Args'[C (0.7), 7.0, 100.0] loop
               Near
                 (Y (17, [Re, Pr]) / Y (12, [Re, Pr]),
                  C (0.453 / 0.332),
                  8.0 * Epsilon);
            end loop;
            for Pr of Args'[1.0, 3.0, 10.0, 30.0, 100.0] loop
               Near (Y (19, [Re, Pr]), Y (17, [Re, Pr]), 0.025);
            end loop;
         end loop;
      end Properties;
      procedure Cross_Precision;
      procedure Cross_Precision is
         type Samples is array (1 .. 3) of Float;
         Data : constant array (0 .. 1, 1 .. 3) of Samples :=
           [[[1000.0, 0.7, 1.5], [1.0E6, 7.0, 2.0], [1.0E7, 100.0, 20.0]],
            [[5.0E5, 0.7, 5.0E5], [2.0E6, 7.0, 3.0E5], [1.0E5, 100.0, 1.0E5]]];
         A    : Args (1 .. 3);
         V    : Long_Float;
      begin
         for Id in 8 .. 16 loop
            for I in 1 .. 3 loop
               for J in 1 .. 3 loop
                  A (J) := Real (Data (Boolean'Pos (Id >= 12), I) (J));
               end loop;
               V := Long_Float (Y (Id, A));
               Assert
                 (Mantissa_Digits = 53
                  or else abs (V - Reference (Id, I))
                          <= 32.0 * Long_Float (Epsilon) * Reference (Id, I),
                  "cross precision");
               Reference (Id, I) := V;
            end loop;
         end loop;
      end Cross_Precision;
      Previous   : Real;
      Res        : constant Args :=
        [0.1, 1.0, 10.0, 100.0, 1000.0, 1.0E4, 1.0E5, 1.0E6];
   begin
      for Id in 0 .. 1 loop
         Assert
           (abs (Y (Id, [1.6E5, 5.0, 2.0]) / Y (Id, [1.0E4, 5.0, 2.0]) - 2.0)
            <= 32.0 * Epsilon,
            "quarter Rayleigh scaling");
      end loop;
      Assert
        (abs (Y (2, [1.0E-10, 1.0]) - C (0.3)) < 1.0E-4
         and abs (Y (4, [1.0E-10, 1.0, 1.0]) - 2.0) < 1.0E-4,
         "small Reynolds limits");
      Assert
        (abs ((Y (3, [1.0E4, 5.0, 5.0]) / Y (3, [1.0E4, 5.0, 10.0]))**4 - 2.0)
         <= 128.0 * Epsilon,
         "wall Prandtl ratio");
      for Id in 5 .. 7 loop
         for Pr of Args'[C (0.7), 7.0, 100.0] loop
            Previous := 0.0;
            for Re of Res loop
               Assert (Y (Id, [Re, Pr, 1.5]) > Previous, "rising Re");
               Previous := Y (Id, [Re, Pr, 1.5]);
            end loop;
         end loop;
      end loop;
      Properties;
      Cross_Precision;
      for Id in 0 .. 21 loop
         Standard (Id);
      end loop;
      Assert (Seen >= 100, "extra coverage");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check
     ("tests/fixtures/values.tsv",
      "tests/data/cylinder_more.tsv",
      "tests/data/heat_flux_plate.tsv");
   Single_Check
     ("tests/fixtures/values_f32.tsv",
      "tests/data/cylinder_more_f32.tsv",
      "tests/data/heat_flux_plate_f32.tsv");
end Convection_Tests;
