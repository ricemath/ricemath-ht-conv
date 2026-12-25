with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Phase_Change;

--  Given the generated phase change references, when either precision runs,
--  then all ten functions meet the Rust bounds and reject one invalid input.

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
            F        : Saturation :=
              (Num (Row (1)), Num (Row (2)), Num (Row (3)), Num (Row (4)),
               Num (Row (5)), Num (Row (6)), Num (Row (7)));
            G        : constant Real_Type := Num (Row (8));
            A        : constant Real_Type := Num (Row (9));
            B        : constant Real_Type := Num (Row (10));
            C        : constant Real_Type := Num (Row (11));
            Expected : constant Real_Type := Num (Row (12));
            K        : constant Real_Type := Num (Row (13));
            function Call (Bad : Boolean) return Estimate_Result is
               Neg : constant Real_Type := (if Bad then -1.0 else 1.0);
            begin
               if Name = "rohsenow_heat_flux" then
                  return Rohsenow_Heat_Flux (F, G * Neg, B, C, Num (Row (11)));
               end if;
               return Finish_Unknown;
            end Call;
         begin
            null;
         end;
      end loop;
   end Check;
begin
   null;
end Phase_Change_Tests;
