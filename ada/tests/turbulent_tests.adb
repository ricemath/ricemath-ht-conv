with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Internal_Turbulent;
with Ricemath_Ht_Conv.Natural_External;

--  Replay of the turbulent tube and natural external rows, and ports of the
--  Rust tests of internal_turbulent.

procedure Turbulent_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names  : constant Fixture_Reader.Field_Vectors.Vector :=
     ["dittus_boelter_nusselt",
      "gnielinski_nusselt",
      "petukhov_friction_factor",
      "churchill_chu_vertical_plate_nusselt",
      "churchill_chu_vertical_plate_laminar_nusselt",
      "churchill_chu_horizontal_cylinder_nusselt",
      "churchill_sphere_natural_nusselt"];
   Counts : constant array (0 .. 6) of Natural :=
     [208, 588, 22, 55, 49, 49, 37];
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path : String);
   procedure Check (Path : String) is
      use Numbers;
      subtype Real is Real_Type;
      type Args is array (Positive range <>) of Real;
      package It is new Ricemath_Ht_Conv.Internal_Turbulent (Numbers);
      package Ne is new Ricemath_Ht_Conv.Natural_External (Numbers);
      Id     : Natural := 0;
      function F (Variant : String; A : Args) return Estimate_Result;
      function F (Variant : String; A : Args) return Estimate_Result
      is (case Id is
            when 0      =>
              It.Dittus_Boelter_Nusselt
                (A (1),
                 A (2),
                 (if Variant = "to_fluid" then To_Fluid else From_Fluid)),
            when 1      => It.Gnielinski_Nusselt (A (1), A (2), A (3)),
            when 2      => It.Petukhov_Friction_Factor (A (1)),
            when 3      =>
              Ne.Churchill_Chu_Vertical_Plate_Nusselt (A (1), A (2)),
            when 4      =>
              Ne.Churchill_Chu_Vertical_Plate_Laminar_Nusselt (A (1), A (2)),
            when 5      =>
              Ne.Churchill_Chu_Horizontal_Cylinder_Nusselt (A (1), A (2)),
            when others => Ne.Churchill_Sphere_Natural_Nusselt (A (1), A (2)));
      procedure Run is new Replay (Numbers, Args, F);
      T      : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      R      : Fixture_Reader.Report;
      Errors : Fixture_Reader.Row;
      function Near (A, B : Real) return Boolean
      is (abs (A / B - One) <= 64.0 * Epsilon);
   begin
      for I in 0 .. 6 loop
         Id := I;
         Run (T, Names (I), R, Errors);
         Assert
           (Errors.Is_Empty,
            (if Errors.Is_Empty
             then Names.Element (I)
             else Errors.First_Element));
         Assert (R.Rows = Counts (I), "fixture coverage");
      end loop;
      --  Pr^0.4 / Pr^0.3 = Pr^0.1, and 4^0.1 = 2^0.2.
      Assert
        (abs
           (It.Dittus_Boelter_Nusselt (1.0E5, 4.0, To_Fluid).Value.Value
            / It.Dittus_Boelter_Nusselt (1.0E5, 4.0, From_Fluid).Value.Value
            - 1.148_698_354_997_035)
         < 1.0E-5,
         "heat flow selects the exponent");
      Assert
        (It.Gnielinski_Nusselt (1000.0, 1.0, 0.03).Kind = No_Value
         and It.Gnielinski_Nusselt (1.0E4, 0.001, 4.0).Kind = No_Value
         and It.Petukhov_Friction_Factor (7.0).Kind = No_Value,
         "no value cases");
      Assert
        (It.Gnielinski_Nusselt (1.0E4, 0.7, -0.03).Fault.Name = "fd"
         and It.Dittus_Boelter_Nusselt (Nan, 0.7, From_Fluid).Fault.Name
             = "re",
         "invalid input names");
      Assert
        (It.Gnielinski_Nusselt (2000.0, 0.7, 0.05).Value.Out_Of_Range = "re"
         and It.Gnielinski_Nusselt (1.0E4, 0.1, 0.03).Value.Out_Of_Range
             = "pr"
         and It.Petukhov_Friction_Factor (5.0E6).Value.Name_Length = 0,
         "range flags");
      Assert
        (Near (It.Gnielinski_Nusselt (9000.0, 1.0, 0.04).Value.Value, 40.0),
         "gnielinski doc example");
      declare
         H : constant Estimate_Result :=
           It.Haaland_Friction_Factor (1.0E5, 0.001);
         S : constant Estimate_Result :=
           It.Swamee_Jain_Friction_Factor (1.0E5, 0.001);
         C : constant Estimate_Result :=
           It.Colebrook_Friction_Factor (1.0E5, 0.001);
      begin
         Assert
           (H.Kind = Success
            and S.Kind = Success
            and C.Kind = Success
            and H.Value.Value in 0.0 .. 0.1
            and S.Value.Value in 0.0 .. 0.1
            and abs (C.Value.Value / H.Value.Value - 1.0) < 0.05,
            "rough tube friction factors agree");
      end;
      Assert
        (It.Haaland_Friction_Factor (1.0E5, -1.0).Fault.Name
         = "rel_roughness",
         "negative roughness");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check ("tests/fixtures/values.tsv");
   Single_Check ("tests/fixtures/values_f32.tsv");
end Turbulent_Tests;
