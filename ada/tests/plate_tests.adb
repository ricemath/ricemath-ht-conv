with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Horizontal_Plate;
with Ricemath_Ht_Conv.Internal_Classic;

--  Fixture replay of the horizontal plate and classic internal-flow
--  functions in f64 and f32, with ports of the Rust tests of horizontal_plate.

procedure Plate_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names : constant Fixture_Reader.Field_Vectors.Vector :=
     ["horizontal_plate_upper_hot_nusselt",
      "horizontal_plate_lower_hot_nusselt",
      "sieder_tate_turbulent_nusselt",
      "colburn_nusselt",
      "petukhov_nusselt",
      "seban_shimazaki_nusselt",
      "skupinski_nusselt",
      "lyon_nusselt"];
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path : String);
   procedure Check (Path : String) is
      use Numbers;
      subtype Real is Real_Type;
      type Args is array (Positive range <>) of Real;
      package Hp is new Ricemath_Ht_Conv.Horizontal_Plate (Numbers);
      package Ic is new Ricemath_Ht_Conv.Internal_Classic (Numbers);
      Id     : Natural := 0;
      function F (Variant : String; A : Args) return Estimate_Result;
      function F (Variant : String; A : Args) return Estimate_Result is
         pragma Unreferenced (Variant);
      begin
         return
           (case Id is
              when 0      => Hp.Horizontal_Plate_Upper_Hot_Nusselt (A (1)),
              when 1      => Hp.Horizontal_Plate_Lower_Hot_Nusselt (A (1)),
              when 2      =>
                Ic.Sieder_Tate_Turbulent_Nusselt (A (1), A (2), A (3)),
              when 3      => Ic.Colburn_Nusselt (A (1), A (2)),
              when 4      => Ic.Petukhov_Nusselt (A (1), A (2), A (3)),
              when 5      => Ic.Seban_Shimazaki_Nusselt (A (1)),
              when 6      => Ic.Skupinski_Nusselt (A (1)),
              when others => Ic.Lyon_Nusselt (A (1)));
      end F;
      procedure Run is new Replay (Numbers, Args, F);
      T      : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      R      : Fixture_Reader.Report;
      Errors : Fixture_Reader.Row;
      Ra     : constant Real := Real (1.0E8);
   begin
      for I in 0 .. 7 loop
         Id := I;
         Run (T, Names (I), R, Errors);
         Assert
           (Errors.Is_Empty,
            Names.Element (I)
            & (if Errors.Is_Empty then "" else ": " & Errors.First_Element));
         Assert (R.Rows > 0 and R.Error_Rows > 0, "fixture coverage");
      end loop;
      --  Port: lower hot at 1e8 is 27.
      Id := 1;
      Assert
        (abs (F ("", [Ra]).Value.Value - Real (27.0)) <= Real (1.0E-5),
         "lower hot at 1e8");
      --  Port: upper hot exceeds lower hot where both are valid.
      for E in 5 .. 10 loop
         declare
            X : constant Real := Real (10.0)**E;
         begin
            Id := 0;
            declare
               U : constant Real := F ("", [X]).Value.Value;
            begin
               Id := 1;
               Assert (U > F ("", [X]).Value.Value, "upper above lower");
            end;
         end;
      end loop;
      --  Port: zero gives No_Value, negative or NaN gives Invalid_Input "ra".
      for I in 0 .. 1 loop
         Id := I;
         Assert (F ("", [Zero]).Kind = No_Value, "zero ra");
         Assert (F ("", [-One]).Kind = Invalid_Input, "negative ra");
         Assert (F ("", [Nan]).Fault.Name = "ra", "nan ra");
      end loop;
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check ("tests/fixtures/values.tsv");
   Single_Check ("tests/fixtures/values_f32.tsv");
end Plate_Tests;
