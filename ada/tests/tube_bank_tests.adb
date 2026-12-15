with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Tube_Bank;

--  Replay of tube bank rows; ports of the Rust tests of src/tube_bank.rs.

procedure Tube_Bank_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names  : constant Fixture_Reader.Field_Vectors.Vector :=
     ["zukauskas_tube_bank_nusselt",
      "zukauskas_row_correction",
      "tube_bank_max_velocity_ratio"];
   Counts : constant array (0 .. 2) of Natural := [484, 52, 92];
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path : String);
   procedure Check (Path : String) is
      use Numbers;
      subtype Real is Real_Type;
      type Args is array (Positive range <>) of Real;
      package Tb is new Ricemath_Ht_Conv.Tube_Bank (Numbers);
      Id     : Natural := 0;
      function Layout (V : String) return Tube_Layout
      is (if V'Length >= 7 and then V (V'First .. V'First + 6) = "aligned"
          then Aligned
          else Staggered);
      function Rows (V : String) return Natural;
      function Rows (V : String) return Natural is
         Slash : Natural := V'First;
      begin
         while V (Slash) /= '/' loop
            Slash := Slash + 1;
         end loop;
         return Natural'Value (V (Slash + 1 .. V'Last));
      end Rows;
      function F (Variant : String; A : Args) return Estimate_Result;
      function F (Variant : String; A : Args) return Estimate_Result
      is (case Id is
            when 0      =>
              Tb.Zukauskas_Tube_Bank_Nusselt
                (Layout (Variant), A (1), A (2), A (3), A (4)),
            when 1      =>
              Tb.Zukauskas_Row_Correction (Layout (Variant), Rows (Variant)),
            when others =>
              Tb.Tube_Bank_Max_Velocity_Ratio
                (Layout (Variant), A (1), A (2)));
      procedure Run is new Replay (Numbers, Args, F);
      T      : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      R      : Fixture_Reader.Report;
      Errors : Fixture_Reader.Row;
      Short  : constant Tb.Row_Table := [(1, 0.5), (3, 0.75)];
   begin
      for I in 0 .. 2 loop
         Id := I;
         Run (T, Names (I), R, Errors);
         Assert
           (Errors.Is_Empty,
            (if Errors.Is_Empty
             then Names.Element (I)
             else Errors.First_Element));
         Assert (R.Rows = Counts (I), "fixture coverage");
      end loop;
      --  Rust: row count at the last entry of a short table is 1.
      Assert (Tb.Row_Factor (3, Short) = One, "last entry of short table");
      --  Rust: inside the interval the value interpolates.
      Assert
        (Tb.Row_Factor (1, Short) = Half and Tb.Row_Factor (2, Short) = 0.625,
         "interpolation inside interval");
      Assert
        (Tb.Zukauskas_Row_Correction (Aligned, 1).Value.Value = 0.70
         and Tb.Zukauskas_Row_Correction (Staggered, 25).Value.Value = One
         and Tb.Zukauskas_Row_Correction (Aligned, 0).Fault.Name = "rows",
         "row correction doc example and rows error");
      Assert
        (Tb.Tube_Bank_Max_Velocity_Ratio (Aligned, 2.0, 2.0).Value.Value = Two
         and Tb.Tube_Bank_Max_Velocity_Ratio (Staggered, 2.0, 0.1).Fault.Name
             = "sl_over_d"
         and Tb.Tube_Bank_Max_Velocity_Ratio (Aligned, 1.0, 2.0).Fault.Name
             = "st_over_d",
         "velocity ratio doc example and errors");
      Assert
        (Tb.Zukauskas_Tube_Bank_Nusselt (Aligned, 1.0E4, 0.7, 0.7, 1.0)
           .Value
           .Name_Length
         = 0
         and Tb.Zukauskas_Tube_Bank_Nusselt (Aligned, 1.0E4, 0.7, 0.7, 0.0)
               .Fault
               .Name
             = "st_over_sl",
         "Nusselt doc example and error");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check ("tests/fixtures/values.tsv");
   Single_Check ("tests/fixtures/values_f32.tsv");
end Tube_Bank_Tests;
