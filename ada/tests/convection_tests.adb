with AUnit.Assertions;
with Fixture_Reader;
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
      function Raw is new Dispatch (Numbers, Args);
      type Dargs is array (Positive range <>) of Long_Float;
      function Ref is new Dispatch (Double, Dargs);
      function F (Id : Natural; A : Args) return Estimate_Result;
      function F (Id : Natural; A : Args) return Estimate_Result is
         Got : constant Estimate_Result := Raw (Id, A);
         B   : Dargs (A'Range);
      begin
         if Got.Kind = Success then
            for I in A'Range loop
               B (I) := Long_Float (A (I));
            end loop;
            declare
               R : constant Long_Float := Ref (Id, B).Value.Value;
            begin
               Assert
                 (abs (Long_Float (Got.Value.Value) - R)
                  <= 32.0 * Long_Float (Epsilon) * R,
                  "float agreement");
            end;
         end if;
         return Got;
      end F;
      function Y (Id : Natural; A : Args) return Real
      is (F (Id, A).Value.Value);
      Counts : array (0 .. 7) of Natural := [others => 0];
      procedure Row_Check (R : Fixture_Reader.Row; Extra : Boolean);
      procedure Row_Check (R : Fixture_Reader.Row; Extra : Boolean) is
         function N (I : Natural) return Long_Float
         is (Fixture_Reader.Number (R (I)));
         Id     : Natural := 0;
         Offset : constant Natural := (if Extra then 0 else 1);
         E      : constant String := R (7);
         Flag   : constant String := R ((if Extra then 8 else 12));
         O      : constant Natural := (if Extra then 4 else 8);
         X      : constant Natural := (if Extra then 5 else 13);
         K      : constant Natural := (if Extra then 6 else 11);
      begin
         while Id < 8 and then Names (Id) /= R (0) loop
            Id := Id + 1;
         end loop;
         if Id = 8 then
            return;
         end if;
         Counts (Id) := Counts (Id) + 1;
         declare
            Got   : constant Estimate_Result :=
              F
                (Id,
                 [Real (N (1 + Offset)),
                  Real (N (2 + Offset)),
                  Real (N (3 + Offset))]);
            Bound : constant Long_Float :=
              (if E /= "-"
               then 0.0
               else
                 N (K)
                 * Long_Float (Epsilon)
                 * (if Extra then abs (N (O)) else N (10)));
         begin
            if E = "NoValue" then
               Assert (Got.Kind = No_Value, "no value");
            elsif E /= "-" then
               Assert (Got.Kind = Invalid_Input, "error kind");
               Assert
                 (Got.Fault.Name
                  = (if Extra then E else E (E'First + 13 .. E'Last)),
                  "error name");
            else
               Assert (Got.Kind = Success, "success");
               Assert
                 (abs (Long_Float (Got.Value.Value) - N (O)) <= Bound,
                  "oracle");
               Assert
                 (Got.Value.Out_Of_Range
                  = (if Flag in "-" | "in" then "" else Flag),
                  "range");
               if R (X) /= "-" then
                  Assert
                    (abs (Long_Float (Got.Value.Value) - N (X))
                     <= (if Extra
                         then 1.0E-12 * abs (N (X))
                         else Bound + abs (N (X) - N (O))),
                     "route X");
               end if;
            end if;
         end;
      end Row_Check;
      procedure Run (File : String; Extra : Boolean);
      procedure Run (File : String; Extra : Boolean) is
         T : constant Fixture_Reader.Table := Fixture_Reader.Read (File);
      begin
         if Extra then
            Row_Check (T.Columns, True);
         end if;
         for R of T.Rows loop
            Row_Check (R, Extra);
         end loop;
      end Run;
      procedure Properties;
      procedure Properties is
         type Grid is array (Positive range <>) of Real;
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
                  end loop;
               end;
            end loop;
         end loop;
         Assert
           (F (7, [1.0E5, 0.7]).Value.Out_Of_Range = "re",
            "finite extrapolation");
      end Properties;
   begin
      Run (Path, False);
      Run (Extra, True);
      Assert
        (Counts (0) = 151
         and Counts (1) = 151
         and Counts (2) = 53
         and Counts (3) = 194
         and Counts (4) = 132,
         "fixture counts");
      for Id in 5 .. 7 loop
         Assert (Counts (Id) > 30, "extra fixture coverage");
      end loop;
      Properties;
   end Check;
   procedure Single_Check is new Check (Single);
   procedure Double_Check is new Check (Double);
begin
   Single_Check
     ("tests/fixtures/values_f32.tsv", "tests/data/cylinder_more_f32.tsv");
   Double_Check ("tests/fixtures/values.tsv", "tests/data/cylinder_more.tsv");
end Convection_Tests;
