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
begin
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
