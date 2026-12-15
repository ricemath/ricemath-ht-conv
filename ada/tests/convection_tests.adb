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
      type Args is array (Positive range <>) of Numbers.Real_Type;
   function Dispatch (Id : Natural; A : Args) return Numbers.Estimate_Result;
   function Dispatch (Id : Natural; A : Args) return Numbers.Estimate_Result is
      use Numbers;
      package Ann is new Ricemath_Ht_Conv.Annulus (Numbers);
      package Cyl is new Ricemath_Ht_Conv.Cylinder_Sphere (Numbers);
   begin
      if Id = 0 then
         return
           Ann.Concentric_Cylinders_Conductivity_Ratio (A (1), A (2), A (3));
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
         Assert (Id = 7, "function id");
         return Cyl.Sanitjai_Goldstein_Cylinder_Nusselt (A (1), A (2));
      end if;
   end Dispatch;
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path, Extra : String);
   procedure Check (Path, Extra : String) is
      use Numbers;
      subtype Real is Real_Type;
      package Ops is new Ricemath_Ht_Conv.Float_Ops (Real);
      type Args is array (Positive range <>) of Real;
      function F is new Dispatch (Numbers, Args);
      type Dargs is array (Positive range <>) of Long_Float;
      function Ref is new Dispatch (Double, Dargs);
      function Y (Id : Natural; A : Args) return Real
      is (F (Id, A).Value.Value);
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      procedure Standard (Id, Rows, Errors, Flags, X : Natural);
      procedure Standard (Id, Rows, Errors, Flags, X : Natural) is
         function Eval (Variant : String; A : Args) return Estimate_Result;
         function Eval (Variant : String; A : Args) return Estimate_Result is
            pragma Unreferenced (Variant);
         begin
            return F (Id, A);
         end Eval;
         procedure Run is new Replay (Numbers, Args, Eval);
         R        : Fixture_Reader.Report;
         Failures : Fixture_Reader.Field_Vectors.Vector;
      begin
         Run (T, Names (Id), R, Failures);
         Assert (Failures.Is_Empty, Names.Element (Id) & " replay");
         Assert
           (R.Rows = Rows
            and R.Error_Rows = Errors
            and R.Flagged_Rows = Flags
            and R.X_Rows = X,
            "counts");
      end Standard;
      procedure More;
      procedure More is
         Data  : constant Fixture_Reader.Table := Fixture_Reader.Read (Extra);
         Count : Natural := 0;
         procedure Row_Check (Row : Fixture_Reader.Row);
         procedure Row_Check (Row : Fixture_Reader.Row) is
            function N (I : Natural) return Long_Float
            is (Fixture_Reader.Number (Row (I)));
            Id : Natural := 5;
         begin
            while Names (Id) /= Row (0) loop
               Id := Id + 1;
            end loop;
            declare
               Got : constant Estimate_Result :=
                 F (Id, [Real (N (1)), Real (N (2)), Real (N (3))]);
            begin
               if Row (7) /= "-" then
                  Assert (Got.Kind = Invalid_Input, "error kind");
                  Assert (Got.Fault.Name = Row (7), "error name");
               else
                  Assert (Got.Kind = Success, "value kind");
                  Assert
                    (abs (Long_Float (Got.Value.Value) - N (4))
                     <= N (6) * Long_Float (Epsilon) * abs (N (4)),
                     "oracle");
                  Assert
                    (Got.Value.Out_Of_Range
                     = (if Row (8) = "-" then "" else Row (8)),
                     "range");
                  if Mantissa_Digits = 53 then
                     Assert
                       (abs (Long_Float (Got.Value.Value) - N (5))
                        <= 1.0E-12 * abs (N (5)),
                        "route X");
                  end if;
                  Count := Count + 1;
               end if;
            end;
         end Row_Check;
      begin
         Row_Check (Data.Columns);
         for Row of Data.Rows loop
            Row_Check (Row);
         end loop;
         Assert (Count >= 100, "extra coverage");
      end More;
      procedure Agreement (Id : Natural; A : Args);
      procedure Agreement (Id : Natural; A : Args) is
         B : Dargs (A'Range);
      begin
         for I in A'Range loop
            B (I) := Long_Float (A (I));
         end loop;
         Assert
           (abs (Long_Float (Y (Id, A)) - Ref (Id, B).Value.Value)
            <= 32.0 * Long_Float (Epsilon) * Ref (Id, B).Value.Value,
            "float agreement");
      end Agreement;
      procedure Properties;
      procedure Properties is
         type Grid is array (Positive range <>) of Real;
         type Points is array (Positive range <>) of Args (1 .. 3);
         Ann    : constant Points :=
           [[1.0E4, Real (Long_Float'(0.7)), 2.0],
            [1.0E6, 7.0, 1.5],
            [1.0E8, Real (Long_Float'(0.7)), 4.0]];
         Cyl    : constant Points :=
           [[3.5, Real (Long_Float'(0.71)), 0.8],
            [1000.0, 10.0, 12.0],
            [76000.0, 380.0, 300.0]];
         Ratios : constant Grid := [1.0, 2.0, Real (Long_Float'(3.2))];
      begin
         for Id in 0 .. 1 loop
            Assert
              (abs (Y (Id, [1.6E5, 5.0, 2.0])
                    / Y (Id, [1.0E4, 5.0, 2.0])
                    - 2.0)
               <= 32.0 * Epsilon,
               "quarter Rayleigh scaling");
            Assert (F (Id, [0.0, 5.0, 2.0]).Kind = No_Value, "zero ra");
            Assert
              (F (Id, [1.0E4, 5.0, 1.0]).Fault.Name = "diameter_ratio",
               "unit ratio");
            for Ra of Grid'[100.0, 1.0E8] loop
               Assert
                 (F (Id, [Ra, 0.7, 2.0]).Value.Out_Of_Range = "ra",
                  "effective Rayleigh flags");
            end loop;
            for A of Ann loop
               Agreement (Id, A);
            end loop;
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
         for I in Cyl'Range loop
            Agreement (2, Cyl (I));
            Agreement (3, Cyl (I));
            Agreement (4, [Cyl (I) (1), Cyl (I) (2), Ratios (I)]);
         end loop;
         for Id in 5 .. 7 loop
            for Pr of Grid'[Real (Long_Float'(0.7)), 7.0, 100.0] loop
               declare
                  Previous : Real := 0.0;
               begin
                  for Re of
                    Grid'
                      [Real (Long_Float'(0.1)),
                       1.0,
                       10.0,
                       100.0,
                       1000.0,
                       1.0E4,
                       1.0E5,
                       1.0E6]
                  loop
                     Assert (Y (Id, [Re, Pr, 1.5]) > Previous, "rising Re");
                     Previous := Y (Id, [Re, Pr, 1.5]);
                     Agreement (Id, [Re, Pr, 1.5]);
                  end loop;
               end;
            end loop;
         end loop;
         Assert
           (F (7, [1.0E5, 0.7]).Value.Out_Of_Range = "re",
            "finite extrapolation");
      end Properties;
   begin
      Standard (0, 151, 39, 60, 0);
      Standard (1, 151, 39, 88, 0);
      Standard (2, 53, 8, 9, 45);
      Standard (3, 194, 12, 72, 168);
      Standard (4, 132, 12, 102, 0);
      More;
      Properties;
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Single_Check
     ("tests/fixtures/values_f32.tsv", "tests/data/cylinder_more_f32.tsv");
   Double_Check ("tests/fixtures/values.tsv", "tests/data/cylinder_more.tsv");
end Convection_Tests;
