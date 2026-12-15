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
   generic
      with package Numbers is new Numerics (<>);
   procedure Check (Path, Extra : String);
   procedure Check (Path, Extra : String) is
      use Numbers;
      subtype Real is Real_Type;
      package Ops is new Ricemath_Ht_Conv.Float_Ops (Real);
      package Ann is new Ricemath_Ht_Conv.Annulus (Numbers);
      package Cyl is new Ricemath_Ht_Conv.Cylinder_Sphere (Numbers);
      type Args is array (Positive range <>) of Real;
      function Evaluate (Name : String; A : Args) return Estimate_Result;
      function Evaluate (Name : String; A : Args) return Estimate_Result is
      begin
         if Name = "concentric_cylinders_conductivity_ratio" then
            return
              Ann.Concentric_Cylinders_Conductivity_Ratio
                (A (1), A (2), A (3));
         elsif Name = "concentric_spheres_conductivity_ratio" then
            return
              Ann.Concentric_Spheres_Conductivity_Ratio (A (1), A (2), A (3));
         elsif Name = "churchill_bernstein_cylinder_nusselt" then
            return Cyl.Churchill_Bernstein_Cylinder_Nusselt (A (1), A (2));
         elsif Name = "zukauskas_cylinder_nusselt" then
            return Cyl.Zukauskas_Cylinder_Nusselt (A (1), A (2), A (3));
         elsif Name = "whitaker_sphere_nusselt" then
            return Cyl.Whitaker_Sphere_Nusselt (A (1), A (2), A (3));
         elsif Name = "fand_cylinder_nusselt" then
            return Cyl.Fand_Cylinder_Nusselt (A (1), A (2));
         elsif Name = "perkins_leppert_cylinder_nusselt" then
            return Cyl.Perkins_Leppert_Cylinder_Nusselt (A (1), A (2), A (3));
         else
            Assert (Name = "sanitjai_goldstein_cylinder_nusselt", Name);
            return Cyl.Sanitjai_Goldstein_Cylinder_Nusselt (A (1), A (2));
         end if;
      end Evaluate;
      T : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
      procedure Replays (Name : String; Rows, Errors, Flags, X : Natural);
      procedure Replays (Name : String; Rows, Errors, Flags, X : Natural) is
         function F (Variant : String; A : Args) return Estimate_Result;
         function F (Variant : String; A : Args) return Estimate_Result is
            pragma Unreferenced (Variant);
         begin
            return Evaluate (Name, A);
         end F;
         procedure Run is new Replay (Numbers, Args, F);
         R        : Fixture_Reader.Report;
         Failures : Fixture_Reader.Field_Vectors.Vector;
      begin
         Run (T, Name, R, Failures);
         for Failure of Failures loop
            Assert (False, Path & ": " & Name & ": " & Failure);
         end loop;
         Assert
           (R.Rows = Rows
            and R.Error_Rows = Errors
            and R.Flagged_Rows = Flags
            and R.X_Rows = X,
            Name & " counts");
      end Replays;
      procedure Extra_Replay;
      procedure Extra_Replay is
         Data  : constant Fixture_Reader.Table := Fixture_Reader.Read (Extra);
         Count : Natural := 0;
         procedure Check_Row (Row : Fixture_Reader.Row);
         procedure Check_Row (Row : Fixture_Reader.Row) is
         begin
            declare
               function N (I : Natural) return Long_Float
               is (Fixture_Reader.Number (Row (I)));
               Got : constant Estimate_Result :=
                 Evaluate
                   (Row (0), (Real (N (1)), Real (N (2)), Real (N (3))));
            begin
               if Row (7) /= "-" then
                  Assert (Got.Kind = Invalid_Input, "extra error kind");
                  Assert (Got.Fault.Name = Row (7), "extra error name");
               else
                  Assert (Got.Kind = Success, "extra value");
                  Assert
                    (abs (Long_Float (Got.Value.Value) - N (4))
                     <= N (6) * Long_Float (Epsilon) * abs (N (4)),
                     Extra & ": " & Row (0) & " oracle");
                  Assert
                    (Got.Value.Out_Of_Range
                     = (if Row (8) = "-" then "" else Row (8)),
                     "extra flag");
                  if Mantissa_Digits = 53 then
                     Assert
                       (abs (Long_Float (Got.Value.Value) - N (5))
                        <= 1.0E-12 * abs (N (5)),
                        "extra route X");
                  end if;
                  Count := Count + 1;
               end if;
            end;
         end Check_Row;
      begin
         Check_Row (Data.Columns);
         for Row of Data.Rows loop
            Check_Row (Row);
         end loop;
         Assert (Count >= 100, "extra replay coverage");
      end Extra_Replay;
      procedure Properties;
      procedure Properties is
         procedure Annulus_Properties (Sphere : Boolean);
         procedure Annulus_Properties (Sphere : Boolean) is
            function F (Ra, Pr, R : Real) return Estimate_Result
            is (if Sphere
                then Ann.Concentric_Spheres_Conductivity_Ratio (Ra, Pr, R)
                else Ann.Concentric_Cylinders_Conductivity_Ratio (Ra, Pr, R));
         begin
            Assert
              (abs (F (1.6E5, 5.0, 2.0).Value.Value
                    / F (1.0E4, 5.0, 2.0).Value.Value
                    - 2.0)
               <= 32.0 * Epsilon,
               "quarter Rayleigh scaling");
            Assert (F (0.0, 5.0, 2.0).Kind = No_Value, "zero Rayleigh");
            Assert
              (F (1.0E4, 5.0, 1.0).Fault.Name = "diameter_ratio",
               "unit diameter ratio");
            Assert
              (F (100.0, 0.7, 2.0).Value.Out_Of_Range = "ra"
               and F (1.0E8, 0.7, 2.0).Value.Out_Of_Range = "ra",
               "effective Rayleigh flags");
         end Annulus_Properties;
      begin
         Annulus_Properties (False);
         Annulus_Properties (True);
         Assert
           (abs (Cyl.Churchill_Bernstein_Cylinder_Nusselt (1.0E-10, 1.0)
                   .Value
                   .Value
                 - Real (Long_Float'(0.3)))
            < 1.0E-4,
            "small Reynolds cylinder limit");
         Assert
           (abs (Cyl.Whitaker_Sphere_Nusselt (1.0E-10, 1.0, 1.0).Value.Value
                 - 2.0)
            < 1.0E-4,
            "small Reynolds sphere limit");
         Assert
           (abs (Cyl.Zukauskas_Cylinder_Nusselt (1.0E4, 5.0, 5.0).Value.Value
                 / Cyl.Zukauskas_Cylinder_Nusselt (1.0E4, 5.0, 10.0)
                     .Value
                     .Value
                 / Ops.Sqrt (Ops.Sqrt (2.0))
                 - 1.0)
            <= 32.0 * Epsilon,
            "wall Prandtl ratio");
      end Properties;
   begin
      Replays ("concentric_cylinders_conductivity_ratio", 151, 39, 60, 0);
      Replays ("concentric_spheres_conductivity_ratio", 151, 39, 88, 0);
      Replays ("churchill_bernstein_cylinder_nusselt", 53, 8, 9, 45);
      Replays ("zukauskas_cylinder_nusselt", 194, 12, 72, 168);
      Replays ("whitaker_sphere_nusselt", 132, 12, 102, 0);
      Extra_Replay;
      Properties;
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Single_Check
     ("tests/fixtures/values_f32.tsv", "tests/data/cylinder_more_f32.tsv");
   Double_Check ("tests/fixtures/values.tsv", "tests/data/cylinder_more.tsv");
end Convection_Tests;
