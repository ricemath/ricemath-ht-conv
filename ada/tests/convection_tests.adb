with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Float_Ops;
with Ricemath_Ht_Conv.Annulus;
with Ricemath_Ht_Conv.Cylinder_Sphere;

procedure Convection_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   Names : constant Fixture_Reader.Field_Vectors.Vector :=
     ["concentric_cylinders_conductivity_ratio",
      "concentric_spheres_conductivity_ratio",
      "churchill_bernstein_cylinder_nusselt",
      "zukauskas_cylinder_nusselt",
      "whitaker_sphere_nusselt",
      "fand_cylinder_nusselt",
      "perkins_leppert_cylinder_nusselt",
      "sanitjai_goldstein_cylinder_nusselt"];
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path, Extra : String);
   procedure Check (Path, Extra : String) is
      use Numbers;
      subtype Real is Real_Type;
      package Ops is new Ricemath_Ht_Conv.Float_Ops (Real);
      type Args is array (Positive range <>) of Real;
      function F (Id : Natural; A : Args) return Estimate_Result;
      function F (Id : Natural; A : Args) return Estimate_Result is
         package Ann is new Ricemath_Ht_Conv.Annulus (Numbers);
         package Cyl is new Ricemath_Ht_Conv.Cylinder_Sphere (Numbers);
      begin
         if Id = 0 then
            return
              Ann.Concentric_Cylinders_Conductivity_Ratio
                (A (1), A (2), A (3));
         elsif Id = 1 then
            return
              Ann.Concentric_Spheres_Conductivity_Ratio (A (1), A (2), A (3));
         elsif Id = 2 then
            return Cyl.Churchill_Bernstein_Cylinder_Nusselt (A (1), A (2));
         elsif Id = 3 then
            return Cyl.Zukauskas_Cylinder_Nusselt (A (1), A (2), A (3));
         elsif Id = 4 then
            return Cyl.Whitaker_Sphere_Nusselt (A (1), A (2), A (3));
         elsif Id = 5 then
            return Cyl.Fand_Cylinder_Nusselt (A (1), A (2));
         elsif Id = 6 then
            return Cyl.Perkins_Leppert_Cylinder_Nusselt (A (1), A (2), A (3));
         else
            return Cyl.Sanitjai_Goldstein_Cylinder_Nusselt (A (1), A (2));
         end if;
      end F;
      function Y (Id : Natural; A : Args) return Real
      is (F (Id, A).Value.Value);
      Seen     : Natural := 0;
      procedure Standard (Id, Count : Natural);
      procedure Standard (Id, Count : Natural) is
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
      begin
         if Id >= 5 then
            declare
               Data : Fixture_Reader.Table := Fixture_Reader.Read (Extra);
            begin
               Data.Rows.Prepend (Data.Columns);
               T.Rows.Clear;
               for V of Data.Rows loop
                  T.Rows.Append
                    (Fixture_Reader.Row'
                       [V (0),
                        "",
                        V (1),
                        V (2),
                        V (3),
                        V (1),
                        V (1),
                        (if V (7) = "-" then "-" else "InvalidInput:" & V (7)),
                        V (4),
                        V (4),
                        V (4),
                        V (6),
                        (if V (8) = "-" then "in" else V (8)),
                        (if Mantissa_Digits = 53 then V (5) else "-"),
                        "-"]);
               end loop;
            end;
         end if;
         Run (T, Names (Id), R, Errors);
         Assert (Errors.Is_Empty, "fixture replay");
         Assert ((if Id < 5 then R.Rows = Count else R.Rows > 30), "counts");
         if Id >= 5 then
            Seen := Seen + R.Rows - R.Error_Rows;
         end if;
      end Standard;
      type Grid is array (Positive range <>) of Real;
      Previous : Real;
      Res      : constant Grid :=
        [0.1, 1.0, 10.0, 100.0, 1000.0, 1.0E4, 1.0E5, 1.0E6];
   begin
      for Id in 0 .. 1 loop
         Assert
           (abs (Y (Id, [1.6E5, 5.0, 2.0]) / Y (Id, [1.0E4, 5.0, 2.0]) - 2.0)
            <= 32.0 * Epsilon,
            "quarter Rayleigh scaling");
      end loop;
      Assert
        (abs (Y (2, [1.0E-10, 1.0]) - Real (Long_Float'(0.3))) < 1.0E-4
         and abs (Y (4, [1.0E-10, 1.0, 1.0]) - 2.0) < 1.0E-4,
         "small Reynolds limits");
      Assert
        (abs (Y (3, [1.0E4, 5.0, 5.0])
              / Y (3, [1.0E4, 5.0, 10.0])
              / Ops.Sqrt (Ops.Sqrt (2.0))
              - 1.0)
         <= 32.0 * Epsilon,
         "wall Prandtl ratio");
      for Id in 5 .. 7 loop
         for Pr of Grid'[Real (Long_Float'(0.7)), 7.0, 100.0] loop
            Previous := 0.0;
            for Re of Res loop
               Assert (Y (Id, [Re, Pr, 1.5]) > Previous, "rising Re");
               Previous := Y (Id, [Re, Pr, 1.5]);
            end loop;
         end loop;
      end loop;
      Assert
        (F (7, [1.0E5, 0.7]).Value.Out_Of_Range = "re",
         "finite extrapolation");
      Standard (0, 151);
      Standard (1, 151);
      Standard (2, 53);
      Standard (3, 194);
      Standard (4, 132);
      Standard (5, 0);
      Standard (6, 0);
      Standard (7, 0);
      Assert (Seen >= 100, "extra coverage");
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Single_Check
     ("tests/fixtures/values_f32.tsv", "tests/data/cylinder_more_f32.tsv");
   Double_Check ("tests/fixtures/values.tsv", "tests/data/cylinder_more.tsv");
end Convection_Tests;
