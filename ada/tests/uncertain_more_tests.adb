with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Annulus;
with Ricemath_Ht_Conv.Enclosure;
with Ricemath_Ht_Conv.Fin;
with Ricemath_Ht_Conv.Flat_Plate;
with Ricemath_Ht_Conv.Horizontal_Plate;
with Ricemath_Ht_Conv.Internal_Laminar;
with Ricemath_Ht_Conv.Internal_Turbulent;
with Ricemath_Ht_Conv.Natural_External;

--  Tests of more Measured forms: the rows of
--  tests/data/uncertain_reference.tsv (value, gradient, std_dev with a
--  relative input std_dev of 1 %), read from the file, never typed here.
--  Each row is found by its name in Call.

procedure Uncertain_More_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;
   package An is new Ricemath_Ht_Conv.Annulus (Double);
   package Ne is new Ricemath_Ht_Conv.Natural_External (Double);
   package En is new Ricemath_Ht_Conv.Enclosure (Double);
   package Fi is new Ricemath_Ht_Conv.Fin (Double);
   package Fp is new Ricemath_Ht_Conv.Flat_Plate (Double);
   package Il is new Ricemath_Ht_Conv.Internal_Laminar (Double);
   package Hp is new Ricemath_Ht_Conv.Horizontal_Plate (Double);
   package It is new Ricemath_Ht_Conv.Internal_Turbulent (Double);
   subtype Real is Long_Float;
   use Ada.Numerics.Long_Elementary_Functions;
   Path : constant String := "tests/data/uncertain_reference.tsv";

   function Field (Line : String; N : Positive) return String;
   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Line (First .. Line'Last);
   end Field;

   function Item (List : String; N : Positive) return Real;
   function Item (List : String; N : Positive) return Real is
      First : Positive := List'First;
      Count : Positive := 1;
   begin
      for I in List'Range loop
         if List (I) = ',' then
            if Count = N then
               return Real'Value (List (First .. I - 1));
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Real'Value (List (First .. List'Last));
   end Item;

   function Near (A, B : Real) return Boolean
   is (abs (A - B) <= 1.0E-9 * abs (B) + 1.0E-300);

   --  Number of inputs of a function of this file; 0 when it is not here.
   function Inputs (Name : String) return Natural
   is (if Name = "concentric_cylinders_conductivity_ratio"
         or Name = "concentric_spheres_conductivity_ratio"
       then 3
       elsif Name = "churchill_chu_vertical_plate_nusselt"
         or Name = "churchill_chu_vertical_plate_laminar_nusselt"
         or Name = "churchill_chu_horizontal_cylinder_nusselt"
         or Name = "churchill_sphere_natural_nusselt"
       then 2
       elsif Name = "globe_dropkin_horizontal_enclosure_nusselt"
       then 2
       elsif Name = "macgregor_emery_vertical_enclosure_nusselt"
         or Name = "catton_vertical_enclosure_nusselt"
       then 3
       elsif Name = "colebrook_friction_factor"
         or Name = "annular_fin_efficiency_adiabatic_tip"
       then 2
       elsif Name = "annular_fin_efficiency_convective_tip"
       then 3
       elsif Name = "hollands_horizontal_enclosure_nusselt"
         or Name = "horizontal_plate_upper_hot_nusselt"
       then 1
       elsif Name = "churchill_ozoe_flat_plate_local_nusselt"
         or Name = "churchill_ozoe_heat_flux_local_nusselt"
       then 2
       elsif Name = "flat_plate_mixed_average_nusselt"
       then 3
       elsif Name = "sieder_tate_laminar_nusselt"
       then 4
       elsif Name = "vdi_laminar_mean_nusselt_t"
       then 3
       elsif Name = "shah_london_rectangular_nusselt_t"
         or Name = "shah_london_rectangular_nusselt_h1"
       then 1
       else 0);

   subtype Real_Array is An.U.Real_Array;

   type Out_Rec is record
      Ok    : Boolean;
      Value : Real;
      Sd    : Real;
      G     : Real_Array (1 .. 4);
   end record;

   function Call (Name : String; M : Real_Array) return Out_Rec;
   function Call (Name : String; M : Real_Array) return Out_Rec is
      function A (K : Positive) return An.U.Measured
      is (An.U.Measure (M (2 * K - 1), M (2 * K)));
      function N (K : Positive) return Ne.U.Measured
      is (Ne.U.Measure (M (2 * K - 1), M (2 * K)));
      function I (K : Positive) return Il.U.Measured
      is (Il.U.Measure (M (2 * K - 1), M (2 * K)));
      function Of_Il (R : Il.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True,
             R.Value,
             R.Std_Dev,
             [R.Gradient (1),
              (if R.Count > 1 then R.Gradient (2) else 0.0),
              (if R.Count > 2 then R.Gradient (3) else 0.0),
              (if R.Count > 3 then R.Gradient (4) else 0.0)])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
      function E (K : Positive) return En.U.Measured
      is (En.U.Measure (M (2 * K - 1), M (2 * K)));
      function Of_En (R : En.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True,
             R.Value,
             R.Std_Dev,
             [R.Gradient (1),
              (if R.Count > 1 then R.Gradient (2) else 0.0),
              (if R.Count > 2 then R.Gradient (3) else 0.0),
              0.0])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
      function Of_Hp (R : Hp.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True, R.Value, R.Std_Dev, [R.Gradient (1), 0.0, 0.0, 0.0])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
      function T (K : Positive) return It.U.Measured
      is (It.U.Measure (M (2 * K - 1), M (2 * K)));
      function Of_It (R : It.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True,
             R.Value,
             R.Std_Dev,
             [R.Gradient (1), R.Gradient (2), 0.0, 0.0])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
      function Q (K : Positive) return Fi.U.Measured
      is (Fi.U.Measure (M (2 * K - 1), M (2 * K)));
      function Of_Fi (R : Fi.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True,
             R.Value,
             R.Std_Dev,
             [R.Gradient (1),
              R.Gradient (2),
              (if R.Count > 2 then R.Gradient (3) else 0.0),
              0.0])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
      function F (K : Positive) return Fp.U.Measured
      is (Fp.U.Measure (M (2 * K - 1), M (2 * K)));
      function Of_Fp (R : Fp.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True,
             R.Value,
             R.Std_Dev,
             [R.Gradient (1),
              R.Gradient (2),
              (if R.Count > 2 then R.Gradient (3) else 0.0),
              0.0])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
      function Of_An (R : An.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True,
             R.Value,
             R.Std_Dev,
             [R.Gradient (1), R.Gradient (2), R.Gradient (3), 0.0])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
      function Of_Ne (R : Ne.U.Result) return Out_Rec
      is (if R.Kind = Success
          then
            (True,
             R.Value,
             R.Std_Dev,
             [R.Gradient (1), R.Gradient (2), 0.0, 0.0])
          else (False, 0.0, 0.0, [0.0, 0.0, 0.0, 0.0]));
   begin
      if Name = "concentric_cylinders_conductivity_ratio" then
         return
           Of_An
             (An.Concentric_Cylinders_Conductivity_Ratio
                (A (1), A (2), A (3)));
      elsif Name = "concentric_spheres_conductivity_ratio" then
         return
           Of_An
             (An.Concentric_Spheres_Conductivity_Ratio (A (1), A (2), A (3)));
      elsif Name = "churchill_chu_vertical_plate_nusselt" then
         return Of_Ne (Ne.Churchill_Chu_Vertical_Plate_Nusselt (N (1), N (2)));
      elsif Name = "churchill_chu_vertical_plate_laminar_nusselt" then
         return
           Of_Ne
             (Ne.Churchill_Chu_Vertical_Plate_Laminar_Nusselt (N (1), N (2)));
      elsif Name = "churchill_chu_horizontal_cylinder_nusselt" then
         return
           Of_Ne (Ne.Churchill_Chu_Horizontal_Cylinder_Nusselt (N (1), N (2)));
      elsif Name = "globe_dropkin_horizontal_enclosure_nusselt" then
         return
           Of_En
             (En.Globe_Dropkin_Horizontal_Enclosure_Nusselt (E (1), E (2)));
      elsif Name = "macgregor_emery_vertical_enclosure_nusselt" then
         return
           Of_En
             (En.Macgregor_Emery_Vertical_Enclosure_Nusselt
                (E (1), E (2), E (3)));
      elsif Name = "annular_fin_efficiency_adiabatic_tip" then
         return Of_Fi (Fi.Annular_Fin_Efficiency_Adiabatic_Tip (Q (1), Q (2)));
      elsif Name = "annular_fin_efficiency_convective_tip" then
         return
           Of_Fi
             (Fi.Annular_Fin_Efficiency_Convective_Tip (Q (1), Q (2), Q (3)));
      elsif Name = "horizontal_plate_upper_hot_nusselt" then
         return
           Of_Hp
             (Hp.Horizontal_Plate_Upper_Hot_Nusselt
                (Hp.U.Measure (M (1), M (2))));
      elsif Name = "colebrook_friction_factor" then
         return Of_It (It.Colebrook_Friction_Factor (T (1), T (2)));
      elsif Name = "hollands_horizontal_enclosure_nusselt" then
         return Of_En (En.Hollands_Horizontal_Enclosure_Nusselt (E (1)));
      elsif Name = "catton_vertical_enclosure_nusselt" then
         return
           Of_En (En.Catton_Vertical_Enclosure_Nusselt (E (1), E (2), E (3)));
      elsif Name = "flat_plate_mixed_average_nusselt" then
         return
           Of_Fp (Fp.Flat_Plate_Mixed_Average_Nusselt (F (1), F (2), F (3)));
      elsif Name = "churchill_ozoe_flat_plate_local_nusselt" then
         return
           Of_Fp (Fp.Churchill_Ozoe_Flat_Plate_Local_Nusselt (F (1), F (2)));
      elsif Name = "churchill_ozoe_heat_flux_local_nusselt" then
         return
           Of_Fp (Fp.Churchill_Ozoe_Heat_Flux_Local_Nusselt (F (1), F (2)));
      elsif Name = "sieder_tate_laminar_nusselt" then
         return
           Of_Il (Il.Sieder_Tate_Laminar_Nusselt (I (1), I (2), I (3), I (4)));
      elsif Name = "vdi_laminar_mean_nusselt_t" then
         return Of_Il (Il.Vdi_Laminar_Mean_Nusselt_T (I (1), I (2), I (3)));
      elsif Name = "shah_london_rectangular_nusselt_t" then
         return Of_Il (Il.Shah_London_Rectangular_Nusselt_T (I (1)));
      elsif Name = "shah_london_rectangular_nusselt_h1" then
         return Of_Il (Il.Shah_London_Rectangular_Nusselt_H1 (I (1)));
      else
         return Of_Ne (Ne.Churchill_Sphere_Natural_Nusselt (N (1), N (2)));
      end if;
   end Call;

   File : Ada.Text_IO.File_Type;
   Rows : Natural := 0;
begin
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
   declare
      Header : constant String := Ada.Text_IO.Get_Line (File);
   begin
      Assert (Header'Length > 0, "reference header");
   end;
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
         Name : constant String := Field (Line, 1);
         N    : constant Natural := Inputs (Name);
      begin
         if N > 0 then
            declare
               Xs    : constant String := Field (Line, 2);
               Gs    : constant String := Field (Line, 4);
               Value : constant Real := Real'Value (Field (Line, 3));
               M     : An.U.Real_Array (1 .. 2 * N);
               Sum   : Real := 0.0;
            begin
               for K in 1 .. N loop
                  M (2 * K - 1) := Item (Xs, K);
                  M (2 * K) := 0.01 * Item (Xs, K);
               end loop;
               declare
                  R : constant Out_Rec := Call (Name, M);
               begin
                  Assert (R.Ok, Name & " succeeds");
                  Assert (Near (R.Value, Value), Name & " value");
                  for K in 1 .. N loop
                     Assert
                       (Near (R.G (K), Item (Gs, K)),
                        Name & " gradient" & Integer'Image (K));
                     Sum := Sum + (R.G (K) * M (2 * K))**2;
                  end loop;
                  Assert (Near (R.Sd, Sqrt (Sum)), Name & " sd");
               end;
               Rows := Rows + 1;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Rows = 42, "rows of this file");
   --  An invalid input keeps the plain error.
   Assert
     (An.Concentric_Cylinders_Conductivity_Ratio
        (An.U.Measure (1.0E5, 1.0),
         An.U.Measure (0.7, 0.01),
         An.U.Measure (-2.0, 0.1))
        .Kind
      = Invalid_Input,
      "annulus invalid input");
end Uncertain_More_Tests;
