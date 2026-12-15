with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Internal_Laminar;

--  Replay of the hausen and sieder_tate_laminar rows, and ports of the Rust
--  tests of internal_laminar: the closed forms and the error order.
procedure Laminar_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names  : constant Fixture_Reader.Field_Vectors.Vector :=
     ["hausen_nusselt", "sieder_tate_laminar_nusselt"];
   Counts : constant array (0 .. 1) of Natural := [155, 335];
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path : String);
   procedure Check (Path : String) is
      use Numbers;
      subtype Real is Real_Type;
      type Args is array (Positive range <>) of Real;
      package Il is new Ricemath_Ht_Conv.Internal_Laminar (Numbers);
      Id     : Natural := 0;
      function F (Variant : String; A : Args) return Estimate_Result;
      function F (Variant : String; A : Args) return Estimate_Result is
         pragma Unreferenced (Variant);
      begin
         return
           (if Id = 0
            then Il.Hausen_Nusselt (A (1), A (2), A (3))
            else Il.Sieder_Tate_Laminar_Nusselt (A (1), A (2), A (3), A (4)));
      end F;
      procedure Run is new Replay (Numbers, Args, F);
      T      : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      R      : Fixture_Reader.Report;
      Errors : Fixture_Reader.Row;
      function Near (A, B : Real) return Boolean
      is (abs (A / B - One) <= 64.0 * Epsilon);
   begin
      for I in 0 .. 1 loop
         Id := I;
         Run (T, Names (I), R, Errors);
         Assert
           (Errors.Is_Empty,
            (if Errors.Is_Empty
             then Names.Element (I)
             else Errors.First_Element));
         Assert (R.Rows = Counts (I), "fixture coverage");
      end loop;
      --  Hausen at D/L = 0 is 3.66; Shah entry at D/L = 0 is 3.657.
      Assert
        (Near (Il.Hausen_Nusselt (1000.0, 1.0, 0.0).Value.Value, 3.66),
         "hausen fully developed");
      Assert
        (Near
           (Il.Shah_Entry_Mean_Nusselt_T (1000.0, 7.0, 0.0).Value.Value,
            3.657),
         "shah fully developed");
      --  VDI example of the Rust doc test: 14.579 within 1e-3.
      Assert
        (abs
           (Il.Vdi_Laminar_Mean_Nusselt_T (1000.0, 7.0, 1.0 / 14.0)
              .Value
              .Value
            - 14.579)
         < 1.0E-3,
         "vdi example");
      Assert
        (Il.Sieder_Tate_Laminar_Nusselt (1000.0, 1.0, 0.0, 1.0).Kind
         = No_Value,
         "sieder tate no value at zero d/l");
      Assert
        (Il.Hausen_Nusselt (1000.0, 1.0, -1.0).Fault.Name = "d_over_l",
         "hausen negative d/l");
      Assert
        (Il.Hausen_Nusselt (3000.0, 1.0, 0.1).Value.Name_Length = 2,
         "hausen flag re");
      --  Rectangular ducts: square values and the aspect check.
      Assert
        (Il.Shah_London_Rectangular_Nusselt_T (1.0).Kind = Success
         and Il.Shah_London_Rectangular_Nusselt_H1 (1.0).Kind = Success,
         "rectangular square");
      Assert
        (Il.Shah_London_Rectangular_Nusselt_T (0.0).Value.Value > 7.0
         and Il.Shah_London_Rectangular_Nusselt_H1 (0.0).Value.Value > 8.0,
         "rectangular parallel plates");
      Assert
        (Il.Shah_London_Rectangular_Nusselt_T (1.5).Fault.Reason
         = "must be at most 1",
         "aspect above 1");
      Assert
        (Il.Shah_London_Rectangular_Nusselt_H1 (-0.5).Fault.Name = "aspect",
         "aspect below 0");
      declare
         D : constant Scalar_Result :=
           Il.Rectangular_Hydraulic_Diameter (2.0, 2.0);
      begin
         Assert (D.Kind = Success and then Near (D.Value, 2.0), "square d_h");
      end;
      Assert
        (Il.Rectangular_Hydraulic_Diameter (2.0, -1.0).Fault.Name = "height",
         "hydraulic height check");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Double_Check ("tests/fixtures/values.tsv");
   Single_Check ("tests/fixtures/values_f32.tsv");
end Laminar_Tests;
