with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Phase_Change is
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real_Type);
   use Chk;
   use Ops;

   function Bad_Name (V : Real_Type) return Boolean;
   function Density_Fault (F : Saturation) return String;
   function Invalid_Density (Name : String) return Estimate_Result;
   function Density_Result (F : Saturation) return Estimate_Result;
   function Rohsenow_Setup
     (Fluid : Saturation; G, Csf, N : Real_Type; Factor, Scale : out Real_Type)
      return Estimate_Result;
   function Film_Scale
     (Fluid : Saturation; G, Delta_T : Real_Type; Scale : out Real_Type)
      return Estimate_Result;
   function Wave_Flag (Re : Real_Type) return String;

   function Bad_Name (V : Real_Type) return Boolean
   is (Is_Bad (V, False));

   function Density_Fault (F : Saturation) return String
   is (if Bad_Name (F.Liquid_Density)
       then "liquid_density"
       elsif Bad_Name (F.Vapour_Density)
       then "vapour_density"
       elsif F.Liquid_Density <= F.Vapour_Density
       then "liquid_density"
       else "");

   function Invalid_Density (Name : String) return Estimate_Result is
      Reason : constant String := "must be greater than the vapour density";
   begin
      return
        (Invalid_Input, Name'Length, Reason'Length, Invalid (Name, Reason));
   end Invalid_Density;

   --  The first bad density input, as a result.
   function Density_Result (F : Saturation) return Estimate_Result is
   begin
      if Bad_Name (F.Liquid_Density) then
         return Bad ("liquid_density", False);
      elsif Bad_Name (F.Vapour_Density) then
         return Bad ("vapour_density", False);
      end if;
      return Invalid_Density ("liquid_density");
   end Density_Result;

   Ok : constant Estimate_Result := Finish (One, "");

   function Rohsenow_Setup
     (Fluid : Saturation; G, Csf, N : Real_Type; Factor, Scale : out Real_Type)
      return Estimate_Result
   is
      Prl : Real_Type;
   begin
      Factor := Zero;
      Scale := Zero;
      if Density_Fault (Fluid) /= "" then
         return Density_Result (Fluid);
      end if;
      if Bad_Name (Fluid.Liquid_Viscosity) then
         return Bad ("liquid_viscosity", False);
      elsif Bad_Name (Fluid.Liquid_Conductivity) then
         return Bad ("liquid_conductivity", False);
      elsif Bad_Name (Fluid.Liquid_Heat_Capacity) then
         return Bad ("liquid_heat_capacity", False);
      elsif Bad_Name (Fluid.Latent_Heat) then
         return Bad ("latent_heat", False);
      elsif Bad_Name (Fluid.Surface_Tension) then
         return Bad ("surface_tension", False);
      elsif Bad_Name (G) then
         return Bad ("g", False);
      elsif Bad_Name (Csf) then
         return Bad ("csf", False);
      elsif Bad_Name (N) then
         return Bad ("n", False);
      end if;
      Factor :=
        Fluid.Liquid_Viscosity
        * Fluid.Latent_Heat
        * Sqrt
            (G
             * (Fluid.Liquid_Density - Fluid.Vapour_Density)
             / Fluid.Surface_Tension);
      Prl :=
        Fluid.Liquid_Heat_Capacity
        * Fluid.Liquid_Viscosity
        / Fluid.Liquid_Conductivity;
      Scale :=
        Fluid.Liquid_Heat_Capacity / (Csf * Fluid.Latent_Heat * Powf (Prl, N));
      return Ok;
   end Rohsenow_Setup;

   function Rohsenow_Heat_Flux
     (Fluid : Saturation; G, Csf, N, Delta_T : Real_Type)
      return Estimate_Result
   is
      Factor, Scale : Real_Type;
      Setup         : constant Estimate_Result :=
        Rohsenow_Setup (Fluid, G, Csf, N, Factor, Scale);
      X             : Real_Type;
   begin
      if Setup.Kind /= Success then
         return Setup;
      elsif Bad_Name (Delta_T) then
         return Bad ("delta_t", False);
      end if;
      X := Scale * Delta_T;
      return Finish (Factor * X * X * X, "");
   end Rohsenow_Heat_Flux;

   function Rohsenow_Excess_Temperature
     (Fluid : Saturation; G, Csf, N, Heat_Flux : Real_Type)
      return Estimate_Result
   is
      Factor, Scale : Real_Type;
      Setup         : constant Estimate_Result :=
        Rohsenow_Setup (Fluid, G, Csf, N, Factor, Scale);
   begin
      if Setup.Kind /= Success then
         return Setup;
      elsif Bad_Name (Heat_Flux) then
         return Bad ("heat_flux", False);
      end if;
      return Finish (Cbrt (Heat_Flux / Factor) / Scale, "");
   end Rohsenow_Excess_Temperature;

   function Zuber_Large_Plate_Constant return Real_Type
   is (From_F64 (3.141592653589793238 / 24.0));

   function Zuber_Critical_Heat_Flux
     (Fluid : Saturation; G, Plate_Constant : Real_Type) return Estimate_Result
   is
   begin
      if Density_Fault (Fluid) /= "" then
         return Density_Result (Fluid);
      elsif Bad_Name (Fluid.Liquid_Viscosity) then
         return Bad ("liquid_viscosity", False);
      elsif Bad_Name (Fluid.Liquid_Conductivity) then
         return Bad ("liquid_conductivity", False);
      elsif Bad_Name (Fluid.Liquid_Heat_Capacity) then
         return Bad ("liquid_heat_capacity", False);
      elsif Bad_Name (Fluid.Latent_Heat) then
         return Bad ("latent_heat", False);
      elsif Bad_Name (Fluid.Surface_Tension) then
         return Bad ("surface_tension", False);
      elsif Bad_Name (G) then
         return Bad ("g", False);
      elsif Bad_Name (Plate_Constant) then
         return Bad ("constant", False);
      end if;
      return
        Finish
          (Plate_Constant
           * Fluid.Latent_Heat
           * Sqrt (Fluid.Vapour_Density)
           * Sqrt
               (Sqrt
                  (Fluid.Surface_Tension
                   * G
                   * (Fluid.Liquid_Density - Fluid.Vapour_Density))),
           "");
   end Zuber_Critical_Heat_Flux;

   function Inclined_Plate_Gravity
     (G, Angle : Real_Type) return Estimate_Result
   is
      C : Long_Float;
   begin
      if Bad_Name (G) then
         return Bad ("g", False);
      elsif Is_Bad (Angle, True) then
         return Bad ("angle", True);
      end if;
      C := Ada.Numerics.Long_Elementary_Functions.Cos (To_F64 (Angle));
      if C <= 1.0E-12 then
         declare
            Reason : constant String :=
              "must be below pi/2 (measured from the vertical)";
         begin
            return
              (Invalid_Input, 5, Reason'Length, Invalid ("angle", Reason));
         end;
      end if;
      return Finish (G * From_F64 (C), "");
   end Inclined_Plate_Gravity;

   function Film_Scale
     (Fluid : Saturation; G, Delta_T : Real_Type; Scale : out Real_Type)
      return Estimate_Result is
   begin
      Scale := Zero;
      if Density_Fault (Fluid) /= "" then
         return Density_Result (Fluid);
      elsif Bad_Name (Fluid.Liquid_Viscosity) then
         return Bad ("liquid_viscosity", False);
      elsif Bad_Name (Fluid.Liquid_Conductivity) then
         return Bad ("liquid_conductivity", False);
      elsif Bad_Name (Fluid.Liquid_Heat_Capacity) then
         return Bad ("liquid_heat_capacity", False);
      elsif Bad_Name (Fluid.Surface_Tension) then
         return Bad ("surface_tension", False);
      elsif Bad_Name (Fluid.Latent_Heat) then
         return Bad ("latent_heat", False);
      elsif Bad_Name (G) then
         return Bad ("g", False);
      elsif Bad_Name (Delta_T) then
         return Bad ("delta_t", False);
      end if;
      Scale :=
        Two
        * Two
        * Fluid.Liquid_Viscosity
        * Fluid.Liquid_Conductivity
        * Delta_T
        / (G
           * Fluid.Liquid_Density
           * (Fluid.Liquid_Density - Fluid.Vapour_Density)
           * Fluid.Latent_Heat);
      return Ok;
   end Film_Scale;

   function Nusselt_Film_Thickness
     (Fluid : Saturation; G, X, Delta_T : Real_Type) return Estimate_Result
   is
      Scale : Real_Type;
      Setup : constant Estimate_Result :=
        Film_Scale (Fluid, G, Delta_T, Scale);
   begin
      if Setup.Kind /= Success then
         return Setup;
      elsif Bad_Name (X) then
         return Bad ("x", False);
      end if;
      return Finish (Sqrt (Sqrt (Scale * X)), "");
   end Nusselt_Film_Thickness;

   function Nusselt_Film_Local_Coefficient
     (Fluid : Saturation; G, X, Delta_T : Real_Type) return Estimate_Result
   is
      D : constant Estimate_Result :=
        Nusselt_Film_Thickness (Fluid, G, X, Delta_T);
   begin
      if D.Kind /= Success then
         return D;
      end if;
      return Finish (Fluid.Liquid_Conductivity / D.Value.Value, "");
   end Nusselt_Film_Local_Coefficient;

   function Wave_Flag (Re : Real_Type) return String
   is (if not (Re <= From_F64 (30.0)) then "film_reynolds_number" else "");

   function Nusselt_Film_Condensation_Plate
     (Fluid : Saturation; G, Length, Delta_T : Real_Type)
      return Estimate_Result
   is
      Scale        : Real_Type;
      Setup        : constant Estimate_Result :=
        Film_Scale (Fluid, G, Delta_T, Scale);
      H_Mean, Flow : Real_Type;
   begin
      if Setup.Kind /= Success then
         return Setup;
      elsif Bad_Name (Length) then
         return Bad ("length", False);
      end if;
      H_Mean :=
        From_F64 (4.0 / 3.0)
        * (Fluid.Liquid_Conductivity / Sqrt (Sqrt (Scale * Length)));
      Flow := H_Mean * Delta_T * Length / Fluid.Latent_Heat;
      return
        Finish (H_Mean, Wave_Flag (Two * Two * Flow / Fluid.Liquid_Viscosity));
   end Nusselt_Film_Condensation_Plate;

   function Condensate_Flow_Per_Width
     (Mean_Coefficient, Delta_T, Length, Latent_Heat : Real_Type)
      return Estimate_Result is
   begin
      if Bad_Name (Mean_Coefficient) then
         return Bad ("mean_coefficient", False);
      elsif Bad_Name (Delta_T) then
         return Bad ("delta_t", False);
      elsif Bad_Name (Length) then
         return Bad ("length", False);
      elsif Bad_Name (Latent_Heat) then
         return Bad ("latent_heat", False);
      end if;
      return Finish (Mean_Coefficient * Delta_T * Length / Latent_Heat, "");
   end Condensate_Flow_Per_Width;

   function Film_Reynolds_Number
     (Flow, Liquid_Viscosity : Real_Type) return Estimate_Result
   is
      Re : Real_Type;
   begin
      if Bad_Name (Flow) then
         return Bad ("flow", False);
      elsif Bad_Name (Liquid_Viscosity) then
         return Bad ("liquid_viscosity", False);
      end if;
      Re := Two * Two * Flow / Liquid_Viscosity;
      return Finish (Re, Wave_Flag (Re));
   end Film_Reynolds_Number;
end Ricemath_Ht_Conv.Phase_Change;
