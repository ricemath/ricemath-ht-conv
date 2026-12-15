with AUnit.Assertions;
with Ada.Numerics.Generic_Elementary_Functions;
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
   Names     : constant Fixture_Reader.Field_Vectors.Vector :=
     ["horizontal_plate_upper_hot_nusselt",
      "horizontal_plate_lower_hot_nusselt",
      "sieder_tate_turbulent_nusselt",
      "colburn_nusselt",
      "petukhov_nusselt",
      "seban_shimazaki_nusselt",
      "skupinski_nusselt",
      "lyon_nusselt"];
   Reference : array (0 .. 7, 1 .. 3) of Long_Float;
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path, Metal : String);
   procedure Check (Path, Metal : String) is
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
      T      : Fixture_Reader.Table := Fixture_Reader.Read (Path);
      Data   : Fixture_Reader.Table := Fixture_Reader.Read (Metal);
      Norm   : Fixture_Reader.Row;
      R      : Fixture_Reader.Report;
      Errors : Fixture_Reader.Row;
      procedure Properties;
      procedure Properties is
         package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
         function C (V : Long_Float) return Real
         is (Real (V));
         function Y (A : Args) return Real
         is (F ("", A).Value.Value);
         procedure Near (A, B : Real);
         procedure Near (A, B : Real) is
         begin
            Assert (abs (A / B - One) <= 32.0 * Epsilon, "property ratio");
         end Near;
      begin
         Id := 1;
         Near (Y ([1.0E8]), 27.0);
         for E in 5 .. 10 loop
            Id := 0;
            declare
               Upper : constant Real := Y ([10.0**E]);
            begin
               Id := 1;
               Assert (Upper > Y ([10.0**E]), "upper above lower");
            end;
         end loop;
         for I in 0 .. 7 loop
            Id := I;
            for J in 1 .. 3 loop
               declare
                  Re : constant Real :=
                    (case J is
                       when 1      => 1.0E4,
                       when 2      => 1.0E5,
                       when others => 2.0E5);
                  Pr : constant Real :=
                    (case J is
                       when 1      => C (Long_Float (Float'(0.7))),
                       when 2      => 5.0,
                       when others => 50.0);
                  V  : constant Long_Float :=
                    Long_Float
                      (Y
                         ((if I < 2
                           then [10.0**(J * 2 + 3)]
                           elsif I < 5
                           then
                             [Re,
                              Pr,
                              (if I = 2
                               then 1.5
                               else C (Long_Float (Float'(0.02))))]
                           else
                             [(case J is
                                 when 1      => 100.0,
                                 when 2      => 1000.0,
                                 when others => 9999.5)])));
               begin
                  if Mantissa_Digits = 53 then
                     Reference (I, J) := V;
                  else
                     Assert
                       (abs (V / Reference (I, J) - 1.0)
                        <= (if I < 5
                            then 32.0 * Long_Float (Epsilon)
                            else 1.0E-5),
                        "f32 agrees with f64");
                  end if;
               end;
            end loop;
         end loop;
         Id := 2;
         declare
            S : constant Real := Y ([1.0E5, 5.0, 1.0]);
         begin
            Near (Y ([1.0E5, 5.0, 2.0]) / S, Fn."**" (2.0, C (0.14)));
            Id := 3;
            Near (Y ([1.0E5, 5.0]) / S, C (0.023) / C (0.027));
         end;
         Id := 4;
         Near
           (Y ([1.0E5, 1.0, C (0.02)]), (C (0.02) / 8.0 * 1.0E5) / C (1.07));
         Assert (F ("", [1.0E5, 7.0, 0.0]).Fault.Name = "fd", "zero fd");
      end Properties;
   begin
      --  Liquid-metal files have no header. Normalize their declared 16-eps
      --  relative bound for the shared replay, without changing fixture data.
      Data.Rows.Prepend (Data.Columns);
      for V of Data.Rows loop
         Norm :=
           [V (0),
            V (1),
            V (2),
            "-",
            "-",
            "-",
            "-",
            V (5),
            V (3),
            V (3),
            V (3),
            "16",
            V (4),
            "-",
            "-"];
         T.Rows.Append (Norm);
      end loop;
      for I in 0 .. 7 loop
         Id := I;
         Run (T, Names (I), R, Errors);
         Assert
           (Errors.Is_Empty,
            Names.Element (I)
            & (if Errors.Is_Empty then "" else ": " & Errors.First_Element));
         Assert (R.Rows > 0 and R.Error_Rows > 0, "fixture coverage");
      end loop;
      Properties;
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
   Double_Check ("tests/fixtures/values.tsv", "tests/data/liquid_metal.tsv");
   Single_Check
     ("tests/fixtures/values_f32.tsv", "tests/data/liquid_metal_f32.tsv");
end Plate_Tests;
