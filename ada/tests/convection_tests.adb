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
      type Args is array (Positive range <>) of Numbers.Real_Type;
   function Dispatch (Name : String; A : Args) return Numbers.Estimate_Result;
   function Dispatch (Name : String; A : Args) return Numbers.Estimate_Result
   is
      use Numbers;
      package Ann is new Ricemath_Ht_Conv.Annulus (Numbers);
      package Cyl is new Ricemath_Ht_Conv.Cylinder_Sphere (Numbers);
   begin
      if Name = "concentric_cylinders_conductivity_ratio" then
         return
           Ann.Concentric_Cylinders_Conductivity_Ratio (A (1), A (2), A (3));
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
   end Dispatch;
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
      function Evaluate is new Dispatch (Numbers, Args);
      type Double_Args is array (Positive range <>) of Long_Float;
      function Reference is new Dispatch (Double, Double_Args);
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
                   (Row (0), [Real (N (1)), Real (N (2)), Real (N (3))]);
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
      procedure Error_Order;
      procedure Error_Order is
         procedure Expect (Got : Estimate_Result; Name, Reason : String);
         procedure Expect (Got : Estimate_Result; Name, Reason : String) is
         begin
            Assert (Got.Kind = Invalid_Input, "invalid input kind");
            Assert
              (Got.Fault.Name = Name and Got.Fault.Reason = Reason,
               "input order and error text");
         end Expect;
         Positive_Reason    : constant String :=
           "must be finite and greater than 0";
         Nonnegative_Reason : constant String :=
           "must be finite and at least 0";
         No_Value_Reason    : constant String :=
           "the correlation gives no finite value greater than 0 here";
      begin
         Expect
           (Ann.Concentric_Cylinders_Conductivity_Ratio (-1.0, 0.0, 1.0),
            "ra",
            Nonnegative_Reason);
         Expect
           (Ann.Concentric_Spheres_Conductivity_Ratio (0.0, 0.0, 1.0),
            "pr",
            Positive_Reason);
         Expect
           (Ann.Concentric_Cylinders_Conductivity_Ratio (0.0, 1.0, 1.0),
            "diameter_ratio",
            "must be finite and greater than 1");
         Assert
           (Ann.Concentric_Spheres_Conductivity_Ratio (0.0, 1.0, 2.0)
              .Fault
              .Reason
            = No_Value_Reason,
            "annulus no value text");
         Expect
           (Cyl.Churchill_Bernstein_Cylinder_Nusselt (0.0, 0.0),
            "re",
            Positive_Reason);
         Expect (Cyl.Fand_Cylinder_Nusselt (1.0, 0.0), "pr", Positive_Reason);
         Expect
           (Cyl.Zukauskas_Cylinder_Nusselt (0.0, 0.0, 0.0),
            "re",
            Positive_Reason);
         Expect
           (Cyl.Zukauskas_Cylinder_Nusselt (1.0, 0.0, 0.0),
            "pr",
            Positive_Reason);
         Expect
           (Cyl.Zukauskas_Cylinder_Nusselt (1.0, 1.0, 0.0),
            "pr_wall",
            Positive_Reason);
         Expect
           (Cyl.Whitaker_Sphere_Nusselt (1.0, 1.0, 0.0),
            "viscosity_ratio",
            Positive_Reason);
         Expect
           (Cyl.Perkins_Leppert_Cylinder_Nusselt (1.0, 0.0, 0.0),
            "pr",
            Positive_Reason);
         Expect
           (Cyl.Sanitjai_Goldstein_Cylinder_Nusselt (0.0, 0.0),
            "re",
            Positive_Reason);
      end Error_Order;
      procedure Agreement (Name : String; A : Args);
      procedure Agreement (Name : String; A : Args) is
         B : Double_Args (A'Range);
      begin
         for I in A'Range loop
            B (I) := Long_Float (A (I));
         end loop;
         declare
            Y : constant Long_Float :=
              Long_Float (Evaluate (Name, A).Value.Value);
            R : constant Long_Float := Reference (Name, B).Value.Value;
         begin
            Assert
              (abs (Y - R) <= 32.0 * Long_Float (Epsilon) * R,
               Name & " float agreement");
         end;
      end Agreement;
      procedure Cross_Type_Properties;
      procedure Cross_Type_Properties is
         type Points is array (Positive range <>) of Args (1 .. 3);
         Ann_Points : constant Points :=
           [[1.0E4, Real (Long_Float'(0.7)), 2.0],
            [1.0E6, 7.0, 1.5],
            [1.0E8, Real (Long_Float'(0.7)), 4.0]];
         Cyl_Points : constant Points :=
           [[3.5, Real (Long_Float'(0.71)), Real (Long_Float'(0.8))],
            [1000.0, 10.0, 12.0],
            [76000.0, 380.0, 300.0]];
         type Grid is array (Positive range <>) of Real;
         Prs        : constant Grid := [Real (Long_Float'(0.7)), 7.0, 100.0];
         Res        : constant Grid :=
           [Real (Long_Float'(0.1)),
            1.0,
            10.0,
            100.0,
            1000.0,
            1.0E4,
            1.0E5,
            1.0E6];
         Ratios     : constant Grid := [1.0, 2.0, Real (Long_Float'(3.2))];
      begin
         for A of Ann_Points loop
            Agreement ("concentric_cylinders_conductivity_ratio", A);
            Agreement ("concentric_spheres_conductivity_ratio", A);
         end loop;
         for I in Cyl_Points'Range loop
            declare
               A : constant Args := Cyl_Points (I);
            begin
               Agreement ("churchill_bernstein_cylinder_nusselt", A);
               Agreement ("zukauskas_cylinder_nusselt", A);
               Agreement
                 ("whitaker_sphere_nusselt", [A (1), A (2), Ratios (I)]);
            end;
         end loop;
         for Id in 1 .. 3 loop
            declare
               Name : constant String :=
                 (if Id = 1
                  then "fand_cylinder_nusselt"
                  elsif Id = 2
                  then "perkins_leppert_cylinder_nusselt"
                  else "sanitjai_goldstein_cylinder_nusselt");
            begin
               for Pr of Prs loop
                  declare
                     Previous : Real := 0.0;
                  begin
                     for Re of Res loop
                        declare
                           A : constant Args := [Re, Pr, 1.5];
                           Y : constant Real := Evaluate (Name, A).Value.Value;
                        begin
                           Assert (Y > Previous, Name & " rising Reynolds");
                           Previous := Y;
                           Agreement (Name, A);
                        end;
                     end loop;
                  end;
               end loop;
            end;
         end loop;
         Assert
           (Cyl.Sanitjai_Goldstein_Cylinder_Nusselt
              (1.0E5, Real (Long_Float'(0.7)))
              .Value
              .Out_Of_Range
            = "re",
            "finite extrapolation");
      end Cross_Type_Properties;
   begin
      Replays ("concentric_cylinders_conductivity_ratio", 151, 39, 60, 0);
      Replays ("concentric_spheres_conductivity_ratio", 151, 39, 88, 0);
      Replays ("churchill_bernstein_cylinder_nusselt", 53, 8, 9, 45);
      Replays ("zukauskas_cylinder_nusselt", 194, 12, 72, 168);
      Replays ("whitaker_sphere_nusselt", 132, 12, 102, 0);
      Extra_Replay;
      Properties;
      Error_Order;
      Cross_Type_Properties;
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Single_Check
     ("tests/fixtures/values_f32.tsv", "tests/data/cylinder_more_f32.tsv");
   Double_Check ("tests/fixtures/values.tsv", "tests/data/cylinder_more.tsv");
end Convection_Tests;
