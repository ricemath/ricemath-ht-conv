with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Fin;

--  Tests of the Measured overloads of Fin: the rows of
--  tests/data/uncertain_reference.tsv (value bits, gradient, std_dev), a
--  correlated case and the plain errors, as in tests/uncertain_part3.rs.

procedure Uncertain_Fin_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package F is new Ricemath_Ht_Conv.Fin (Double);
   subtype Real is Long_Float;
   use F.U;
   use Ada.Numerics.Long_Elementary_Functions;

   function Near (A, B : Real) return Boolean
   is (abs (A - B) <= 1.0E-9 * abs (B) + 1.0E-300);

   L  : constant Result :=
     F.Corrected_Fin_Length (Measure (0.05, 0.001), Measure (0.002, 0.0001));
   Lp : constant Double.Estimate_Result :=
     F.Corrected_Fin_Length (0.05, 0.002);
   O  : constant Result :=
     F.Overall_Surface_Efficiency
       (Measure (0.8, 0.01), Measure (0.75, 0.01), Measure (1.0, 0.01));
   Op : constant Double.Estimate_Result :=
     F.Overall_Surface_Efficiency (0.8, 0.75, 1.0);
   procedure Row
     (Name : String; R : Result; Plain : Real; Value : Real; G : Real_Array);
   procedure Row
     (Name : String; R : Result; Plain : Real; Value : Real; G : Real_Array) is
   begin
      Assert (R.Kind = Success, Name & " succeeds");
      Assert (R.Value = Plain, Name & " bits");
      Assert (Near (R.Value, Value), Name & " value");
      for I in G'Range loop
         Assert (Near (R.Gradient (I), G (I)), Name & " gradient" & I'Image);
      end loop;
   end Row;
begin
   --  Rows of tests/data/uncertain_reference.tsv for the four efficiencies.
   Row
     ("straight adiabatic",
      F.Straight_Fin_Efficiency_Adiabatic_Tip (Measure (1.3, 0.01)),
      F.Straight_Fin_Efficiency_Adiabatic_Tip (1.3).Value.Value,
      0.66286396870254334,
      [-0.31186982461496102]);
   Row
     ("pin adiabatic",
      F.Pin_Fin_Efficiency_Adiabatic_Tip (Measure (2.0, 0.01)),
      F.Pin_Fin_Efficiency_Adiabatic_Tip (2.0).Value.Value,
      0.48201379003790844,
      [-0.20568148259237199]);
   Row
     ("straight convective",
      F.Straight_Fin_Efficiency_Convective_Tip
        (Measure (1.3, 0.01), Measure (0.2, 0.01)),
      F.Straight_Fin_Efficiency_Convective_Tip (1.3, 0.2).Value.Value,
      0.60376054984582719,
      [-0.28263056888908818, -0.27763571620819388]);
   Row
     ("straight convective 2",
      F.Straight_Fin_Efficiency_Convective_Tip
        (Measure (0.7, 0.01), Measure (3.0, 0.01)),
      F.Straight_Fin_Efficiency_Convective_Tip (0.7, 3.0).Value.Value,
      0.34629138660430919,
      [-0.267017576793983, -0.071914102881792083]);
   Row
     ("pin convective",
      F.Pin_Fin_Efficiency_Convective_Tip
        (Measure (0.7, 0.01), Measure (1.0, 0.01)),
      F.Pin_Fin_Efficiency_Convective_Tip (0.7, 1.0).Value.Value,
      0.58823529411764707,
      [-0.34602076124567476, -0.20096372363296505]);
   Row
     ("pin convective 2",
      F.Pin_Fin_Efficiency_Convective_Tip
        (Measure (2.0, 0.01), Measure (0.5, 0.01)),
      F.Pin_Fin_Efficiency_Convective_Tip (2.0, 0.5).Value.Value,
      0.39514546758390649,
      [-0.14840803841382284, -0.14519132220724292]);
   Assert
     (F.Straight_Fin_Efficiency_Adiabatic_Tip (Exact (0.0)).Value = 1.0,
      "ml 0 gives 1");
   Assert (L.Kind = Success and then O.Kind = Success, "success");
   Assert (L.Value = Lp.Value.Value, "length bits");
   Assert (O.Value = Op.Value.Value, "efficiency bits");
   Assert (Near (L.Value, 0.052000000000000003), "length value");
   Assert
     (Near (L.Gradient (1), 1.0) and then Near (L.Gradient (2), 1.0),
      "length gradient");
   Assert (Near (L.Std_Dev, Sqrt (0.001**2 + 0.0001**2)), "length sd");
   Assert (Near (O.Value, 0.85000000000000003), "efficiency value");
   Assert (Near (O.Gradient (1), 0.75), "gradient 1");
   Assert (Near (O.Gradient (2), -0.19999999999999996), "gradient 2");
   Assert (Near (O.Gradient (3), 0.14999999999999997), "gradient 3");
   Assert (Image (O) = "", "no note");

   declare
      C : constant Result :=
        F.Corrected_Fin_Length
          (Measure (0.05, 0.001),
           Measure (0.002, 0.0001),
           [1.0, 1.0, 1.0, 1.0]);
   begin
      Assert (Near (C.Std_Dev, 0.0011), "full correlation");
   end;

   declare
      E : constant Result :=
        F.Overall_Surface_Efficiency
          (Measure (1.5, 0.01), Measure (0.75, 0.01), Measure (1.0, 0.01));
      N : constant Result :=
        F.Corrected_Fin_Length (Measure (0.05, -1.0), Exact (0.002));
   begin
      Assert
        (E.Kind = Invalid_Input and then E.Fault.Name = "fin_efficiency",
         "plain error stays");
      Assert
        (N.Kind = Invalid_Input and then N.Fault.Name = "std_dev",
         "negative std_dev");
   end;
end Uncertain_Fin_Tests;
