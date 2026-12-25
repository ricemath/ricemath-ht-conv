with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Internal_Laminar;
with Ricemath_Ht_Conv.Tube_Bank;
with Ricemath_Ht_Conv.Flat_Plate;

--  Tests of the Measured overloads of Internal_Laminar (hydraulic diameter)
--  and Tube_Bank (max velocity ratio): the rows of
--  tests/data/uncertain_reference.tsv, a correlated case, the seam case and
--  the near-limit case of tests/uncertain_part4.rs.

procedure Uncertain_Part2_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package L is new Ricemath_Ht_Conv.Internal_Laminar (Double);
   package T is new Ricemath_Ht_Conv.Tube_Bank (Double);
   subtype Real is Long_Float;
   package FP is new Ricemath_Ht_Conv.Flat_Plate (Double);
   use T.U;

   function Near (A, B : Real) return Boolean
   is (abs (A - B) <= 1.0E-9 * abs (B) + 1.0E-300);

   procedure Row
     (Name : String; R : Result; Plain : Real; Value : Real; G : Real_Array);
   procedure Row
     (Name : String; R : Result; Plain : Real; Value : Real; G : Real_Array) is
   begin
      Assert (R.Kind = Success, Name & " succeeds");
      Assert (R.Value = Plain, Name & " bits");
      Assert (Near (R.Value, Value), Name & " value");
      for I in G'Range loop
         if G (I) = 0.0 then
            Assert (R.Gradient (I) = 0.0, Name & " gradient" & I'Image);
         else
            Assert
              (Near (R.Gradient (I), G (I)), Name & " gradient" & I'Image);
         end if;
      end loop;
   end Row;

   procedure Row_L
     (Name  : String;
      R     : L.U.Result;
      Plain : Real;
      Value : Real;
      G     : L.U.Real_Array);
   procedure Row_L
     (Name  : String;
      R     : L.U.Result;
      Plain : Real;
      Value : Real;
      G     : L.U.Real_Array) is
   begin
      Assert (R.Kind = Success, Name & " succeeds");
      Assert (R.Value = Plain, Name & " bits");
      Assert (Near (R.Value, Value), Name & " value");
      for I in G'Range loop
         if G (I) = 0.0 then
            Assert (R.Gradient (I) = 0.0, Name & " gradient" & I'Image);
         else
            Assert
              (Near (R.Gradient (I), G (I)), Name & " gradient" & I'Image);
         end if;
      end loop;
   end Row_L;

   function M (V, S : Real) return T.U.Measured renames T.U.Measure;
   function ML (V, S : Real) return L.U.Measured renames L.U.Measure;
begin
   Row_L
     ("hydraulic 1",
      L.Rectangular_Hydraulic_Diameter (ML (0.02, 0.001), ML (0.05, 0.001)),
      L.Rectangular_Hydraulic_Diameter (0.02, 0.05).Value,
      0.028571428571428572,
      [1.0204081632653061, 0.16326530612244897]);
   Row_L
     ("hydraulic 2",
      L.Rectangular_Hydraulic_Diameter (ML (1.0, 0.01), ML (3.0, 0.01)),
      L.Rectangular_Hydraulic_Diameter (1.0, 3.0).Value,
      1.5,
      [1.125, 0.125]);
   Row
     ("aligned 1",
      T.Tube_Bank_Max_Velocity_Ratio (Aligned, M (2.0, 0.0), M (2.0, 0.0)),
      T.Tube_Bank_Max_Velocity_Ratio (Aligned, 2.0, 2.0).Value.Value,
      2.0,
      [-1.0, 0.0]);
   Row
     ("aligned 2",
      T.Tube_Bank_Max_Velocity_Ratio (Aligned, M (1.5, 0.0), M (1.1, 0.0)),
      T.Tube_Bank_Max_Velocity_Ratio (Aligned, 1.5, 1.1).Value.Value,
      3.0,
      [-4.0, 0.0]);
   Row
     ("staggered 1",
      T.Tube_Bank_Max_Velocity_Ratio (Staggered, M (2.5, 0.0), M (2.0, 0.0)),
      T.Tube_Bank_Max_Velocity_Ratio (Staggered, 2.5, 2.0).Value.Value,
      1.6666666666666667,
      [-0.44444444444444444, 0.0]);
   Row
     ("staggered 2",
      T.Tube_Bank_Max_Velocity_Ratio (Staggered, M (3.0, 0.0), M (1.0, 0.0)),
      T.Tube_Bank_Max_Velocity_Ratio (Staggered, 3.0, 1.0).Value.Value,
      1.8685170918213298,
      [-0.34548893249449536, -1.2911039508021404]);

   --  Correlated case: full gradient and the correlation matrix.
   declare
      R   : constant L.U.Result :=
        L.Rectangular_Hydraulic_Diameter
          (ML (1.0, 0.01), ML (3.0, 0.02), [1.0, 0.5, 0.5, 1.0]);
      Var : constant Real :=
        1.125
        * 1.125
        * 0.01
        * 0.01
        + 0.125 * 0.125 * 0.02 * 0.02
        + 2.0 * 0.5 * 1.125 * 0.125 * 0.01 * 0.02;
   begin
      Assert (R.Kind = Success and then R.Note = "", "corr ok, no note");
      Assert (Near (R.Std_Dev * R.Std_Dev, Var), "correlated std_dev");
   end;

   --  Seam: St = 2.5, Sl = sqrt (1.5) is the corner of the two gaps.
   declare
      R : constant Result :=
        T.Tube_Bank_Max_Velocity_Ratio
          (Staggered, M (2.5, 0.02), M (1.224744871391589, 0.02));
      F : constant Result :=
        T.Tube_Bank_Max_Velocity_Ratio
          (Staggered, M (2.5, 0.01), M (2.0, 0.01));
   begin
      Assert (R.Kind = Success, "seam succeeds");
      Assert (R.Note = "near_limit: longitudinal_pitch", "seam note");
      Assert (R.Std_Dev > 0.0, "seam std_dev");
      Assert (F.Kind = Success and then F.Note = "", "far from the seam");
   end;

   --  Near limit: st_over_d within 2 sd of 1.
   declare
      R : constant Result :=
        T.Tube_Bank_Max_Velocity_Ratio (Aligned, M (1.02, 0.02), M (2.0, 0.0));
   begin
      Assert (R.Note = "near_limit: st_over_d", "near-limit note");
   end;

   --  Plain errors are the plain errors.
   Assert
     (T.Tube_Bank_Max_Velocity_Ratio (Aligned, M (0.5, 0.01), M (2.0, 0.01))
        .Kind
      = Invalid_Input,
      "invalid st_over_d");
   Assert
     (L.Rectangular_Hydraulic_Diameter (ML (-1.0, 0.01), ML (2.0, 0.01)).Kind
      /= Success,
      "invalid width");

   --  Flat plate forms: rows of tests/data/uncertain_reference.tsv, the
   --  correlated variance and the near-limit note (Re near 5e5).
   declare
      function MF (V, S : Real) return FP.U.Measured
      is (FP.U.Measure (V, S));
      R   : constant FP.U.Result :=
        FP.Flat_Plate_Laminar_Local_Nusselt (MF (1.0E5, 0.0), MF (0.7, 0.0));
      A   : constant FP.U.Result :=
        FP.Flat_Plate_Laminar_Average_Nusselt (MF (2.0E4, 0.0), MF (7.0, 0.0));
      H   : constant FP.U.Result :=
        FP.Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
          (MF (1.0E5, 0.0), MF (0.7, 0.0));
      Cr  : constant FP.U.Result :=
        FP.Flat_Plate_Laminar_Local_Nusselt
          (MF (1.0E5, 100.0), MF (0.7, 0.01), [1.0, 0.5, 0.5, 1.0]);
      Nr  : constant FP.U.Result :=
        FP.Flat_Plate_Laminar_Local_Nusselt
          (MF (4.99E5, 1.0E3), MF (0.7, 0.0));
      G1  : constant Real := 0.0004660946321880655;
      G2  : constant Real := 44.389964970291955;
      Var : constant Real :=
        G1
        * G1
        * 1.0E4
        + G2 * G2 * 1.0E-4
        + 2.0 * 0.5 * G1 * G2 * 100.0 * 0.01;
   begin
      Assert (R.Kind = Success, "fp success");
      Assert
        (R.Value
         = FP.Flat_Plate_Laminar_Local_Nusselt (1.0E5, 0.7).Value.Value,
         "fp bits");
      Assert (Near (R.Value, 93.2189264376131), "fp value");
      Assert (Near (R.Gradient (1), G1), "fp g1");
      Assert (Near (R.Gradient (2), G2), "fp g2");
      Assert (Near (A.Value, 179.63146997819107), "avg value");
      Assert (Near (A.Gradient (2), 8.5538795227710035), "avg g2");
      Assert (Near (H.Value, 127.19329420553836), "hf value");
      Assert (Near (H.Gradient (1), 0.00063596647102769178), "hf g1");
      Assert (Near (Cr.Std_Dev * Cr.Std_Dev, Var), "fp correlated");
      Assert (Nr.Note = "near_limit: re", "fp near limit");
   end;

   --  Unheated start factors: rows of tests/data/uncertain_reference.tsv, the
   --  near-limit note (r + 2 sd >= 1) and the plain error.
   declare
      L1 : constant FP.U.Result :=
        FP.Unheated_Start_Laminar_Factor (FP.U.Measure (0.8, 0.0));
      T1 : constant FP.U.Result :=
        FP.Unheated_Start_Turbulent_Factor (FP.U.Measure (0.3, 0.0));
      N1 : constant FP.U.Result :=
        FP.Unheated_Start_Laminar_Factor (FP.U.Measure (0.9, 0.06));
      E1 : constant FP.U.Result :=
        FP.Unheated_Start_Laminar_Factor (FP.U.Measure (1.0, 0.0));
   begin
      Assert (L1.Kind = Success, "unheated laminar");
      Assert
        (L1.Value = FP.Unheated_Start_Laminar_Factor (0.8).Value, "uh bits");
      Assert (Near (L1.Value, 1.8652182049916513), "uh value");
      Assert (Near (L1.Gradient (1), 3.1995293206743162), "uh gradient");
      Assert (Near (T1.Value, 1.0469661186351749), "uht value");
      Assert (Near (T1.Gradient (1), 0.17849010684032622), "uht gradient");
      Assert (N1.Note = "near_limit: xi_over_x", "uh near limit");
      Assert (E1.Kind = Invalid_Input, "uh plain error");
   end;
end Uncertain_Part2_Tests;
