with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Internal_Laminar is
   subtype Real is Real_Type;
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real);
   use Chk;
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;
   Top : constant Long_Float := Long_Float'Last;

   function Re_Flag (Re : Real) return String
   is (if Outside (Re, 0.0, 2300.0) then "re" else "");

   function Bad_Entry (Re, Pr, D_Over_L : Real) return Boolean
   is (Is_Bad (Re, False)
       or else Is_Bad (Pr, False)
       or else Is_Bad (D_Over_L, True));

   function Entry_Fault (Re, Pr : Real) return Estimate_Result
   is (if Is_Bad (Re, False)
       then Bad ("re", False)
       elsif Is_Bad (Pr, False)
       then Bad ("pr", False)
       else Bad ("d_over_l", True));

   function Hausen_Nusselt
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result
   is
      Gz, G13 : Real;
   begin
      if Bad_Entry (Re, Pr, D_Over_L) then
         return Entry_Fault (Re, Pr);
      end if;
      Gz := (D_Over_L * Re) * Pr;
      G13 := Cbrt (Gz);
      return
        Finish
          (C (3.66) + (C (0.0668) * Gz) / (One + C (0.04) * (G13 * G13)),
           Re_Flag (Re));
   end Hausen_Nusselt;

   function Sieder_Tate_Laminar_Nusselt
     (Re, Pr, D_Over_L, Viscosity_Ratio : Real_Type) return Estimate_Result
   is
      G : Real;
   begin
      if Bad_Entry (Re, Pr, D_Over_L) then
         return Entry_Fault (Re, Pr);
      elsif Is_Bad (Viscosity_Ratio, False) then
         return Bad ("viscosity_ratio", False);
      end if;
      G := Cbrt ((D_Over_L * Re) * Pr) * Powf (Viscosity_Ratio, C (0.14));
      return
        Finish
          (C (1.86) * G,
           (if Outside (Re, 0.0, 2300.0)
            then "re"
            elsif Outside (Pr, 0.48, 16700.0)
            then "pr"
            elsif Outside (Viscosity_Ratio, 0.0044, 9.75)
            then "viscosity_ratio"
            elsif Outside (G, 2.0, Top)
            then "gz"
            else ""));
   end Sieder_Tate_Laminar_Nusselt;

   function Vdi_Laminar_Mean_Nusselt_T
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result
   is
      Gz, A, B, Sum : Real;
   begin
      if Bad_Entry (Re, Pr, D_Over_L) then
         return Entry_Fault (Re, Pr);
      end if;
      Gz := (Re * Pr) * D_Over_L;
      A := C (1.615) * Cbrt (Gz) - C (0.7);
      B :=
        Powf (C (2.0) / (One + C (22.0) * Pr), C (1.0) / C (6.0)) * Sqrt (Gz);
      Sum :=
        C (3.66)
        * C (3.66)
        * C (3.66)
        + C (0.7) * C (0.7) * C (0.7)
        + A * A * A
        + B * B * B;
      return
        Finish
          (Cbrt (Sum),
           (if Outside (Re, 0.0, 2300.0)
            then "re"
            elsif Outside (Pr, 0.1, 1000.0)
            then "pr"
            else ""));
   end Vdi_Laminar_Mean_Nusselt_T;

   function Shah_Entry_Mean_Nusselt_T
     (Re, Pr, D_Over_L : Real_Type) return Estimate_Result
   is
      Gz, X, Nu : Real;
   begin
      if Bad_Entry (Re, Pr, D_Over_L) then
         return Entry_Fault (Re, Pr);
      end if;
      Gz := (Re * Pr) * D_Over_L;
      X := One / Gz;
      if X <= C (0.005) then
         Nu := C (1.615) * Cbrt (Gz) - C (0.7);
      elsif X < C (0.03) then
         Nu := C (1.615) * Cbrt (Gz) - C (0.2);
      else
         Nu := C (3.657) + C (0.0499) * Gz;
      end if;
      return Finish (Nu, Re_Flag (Re));
   end Shah_Entry_Mean_Nusselt_T;

   function Aspect_Fault return Estimate_Result
   is (Invalid_Input, 6, 17, Invalid ("aspect", "must be at most 1"));

   function Shah_London_Rectangular_Nusselt_T
     (Aspect : Real_Type) return Estimate_Result
   is
      Poly : Real := C (-0.548);
   begin
      if Is_Bad (Aspect, True) then
         return Bad ("aspect", True);
      elsif Aspect > One then
         return Aspect_Fault;
      end if;
      Poly := C (2.702) + Aspect * Poly;
      Poly := C (-5.119) + Aspect * Poly;
      Poly := C (4.970) + Aspect * Poly;
      Poly := C (-2.610) + Aspect * Poly;
      return Finish (C (7.541) * (One + Aspect * Poly), "");
   end Shah_London_Rectangular_Nusselt_T;

   function Shah_London_Rectangular_Nusselt_H1
     (Aspect : Real_Type) return Estimate_Result
   is
      Poly : Real := C (-0.1861);
   begin
      if Is_Bad (Aspect, True) then
         return Bad ("aspect", True);
      elsif Aspect > One then
         return Aspect_Fault;
      end if;
      Poly := C (1.0578) + Aspect * Poly;
      Poly := C (-2.4765) + Aspect * Poly;
      Poly := C (3.0853) + Aspect * Poly;
      Poly := C (-2.0421) + Aspect * Poly;
      return Finish (C (8.235) * (One + Aspect * Poly), "");
   end Shah_London_Rectangular_Nusselt_H1;

   function Rectangular_Hydraulic_Diameter
     (Width, Height : Real_Type) return Scalar_Result
   is
      Reason : constant String :=
        "hydraulic diameter is not finite and positive";
      Value  : Real;
   begin
      if Is_Bad (Width, False) or else Is_Bad (Height, False) then
         declare
            E : constant Estimate_Result :=
              Bad
                ((if Is_Bad (Width, False) then "width" else "height"), False);
         begin
            return (Invalid_Input, E.Name_Length, E.Reason_Length, E.Fault);
         end;
      end if;
      Value := (Two * Width * Height) / (Width + Height);
      if Is_Finite (Value) and then Value > Zero then
         return (Success, 0, 0, Value);
      end if;
      return (No_Value, 0, Reason'Length, No_Result (Reason));
   end Rectangular_Hydraulic_Diameter;

   function Rectangular_Hydraulic_Diameter
     (Width, Height : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      P : constant Scalar_Result :=
        Rectangular_Hydraulic_Diameter (Width.Value, Height.Value);
   begin
      if P.Kind /= Success then
         return
           (case P.Kind is
              when Invalid_Input =>
                (Invalid_Input, P.Name_Length, P.Reason_Length, 0, 0, P.Fault),
              when No_Value      =>
                (No_Value, P.Name_Length, P.Reason_Length, 0, 0, P.Fault),
              when others        =>
                (Out_Of_Range, P.Name_Length, P.Reason_Length, 0, 0, P.Fault));
      end if;
      declare
         W   : constant Real := Width.Value;
         H   : constant Real := Height.Value;
         Sum : constant Real := W + H;
      begin
         return
           U.Combine
             (P.Value,
              "width,height",
              [W, H],
              [Width.Std_Dev, Height.Std_Dev],
              [-Max, -Max],
              [Max, Max],
              [Two * H * H / (Sum * Sum), Two * W * W / (Sum * Sum)],
              Corr);
      end;
   end Rectangular_Hydraulic_Diameter;

   function Hausen_Nusselt
     (Re, Pr, D_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Hausen_Nusselt (Re.Value, Pr.Value, D_Over_L.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Gz    : constant Real := (D_Over_L.Value * Re.Value) * Pr.Value;
         G23   : constant Real := Powf (Gz, C (2.0 / 3.0));
         Den   : constant Real := One + C (0.04) * G23;
         --  d Nu / d Gz = 0.0668 (1 + 0.04 Gz^(2/3) / 3) / Den^2.
         Slope : constant Real :=
           C (0.0668) * (One + C (0.04) * G23 / C (3.0)) / (Den * Den);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr,d_over_l",
              [Re.Value, Pr.Value, D_Over_L.Value],
              [Re.Std_Dev, Pr.Std_Dev, D_Over_L.Std_Dev],
              [-C (Top), -C (Top), -C (Top)],
              [C (2300.0), C (Top), C (Top)],
              [Slope * D_Over_L.Value * Pr.Value,
               Slope * D_Over_L.Value * Re.Value,
               Slope * Re.Value * Pr.Value],
              Corr);
      end;
   end Hausen_Nusselt;

   function Sieder_Tate_Laminar_Nusselt
     (Re, Pr, D_Over_L, Viscosity_Ratio : U.Measured;
      Corr                              : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Sieder_Tate_Laminar_Nusselt
          (Re.Value, Pr.Value, D_Over_L.Value, Viscosity_Ratio.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Nu : constant Real := Plain.Value.Value;
         Th : constant Real := Nu / C (3.0);
      begin
         return
           U.Combine
             (Nu,
              "re,pr,d_over_l,viscosity_ratio",
              [Re.Value, Pr.Value, D_Over_L.Value, Viscosity_Ratio.Value],
              [Re.Std_Dev,
               Pr.Std_Dev,
               D_Over_L.Std_Dev,
               Viscosity_Ratio.Std_Dev],
              [-C (Top), C (0.48), -C (Top), C (0.0044)],
              [C (2300.0), C (16700.0), C (Top), C (9.75)],
              [Th / Re.Value,
               Th / Pr.Value,
               Th / D_Over_L.Value,
               C (0.14) * Nu / Viscosity_Ratio.Value],
              Corr);
      end;
   end Sieder_Tate_Laminar_Nusselt;

   function Vdi_Laminar_Mean_Nusselt_T
     (Re, Pr, D_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Vdi_Laminar_Mean_Nusselt_T (Re.Value, Pr.Value, D_Over_L.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         R   : constant Real := Re.Value;
         P   : constant Real := Pr.Value;
         L   : constant Real := D_Over_L.Value;
         Gz  : constant Real := R * P * L;
         A   : constant Real :=
           C (1.615) * Ops.Powf (Gz, C (1.0 / 3.0)) - C (0.7);
         K   : constant Real :=
           Ops.Powf (C (2.0) / (One + C (22.0) * P), C (1.0 / 6.0));
         B   : constant Real := K * Ops.Sqrt (Gz);
         Sum : constant Real :=
           C (3.66)
           * C (3.66)
           * C (3.66)
           + C (0.7) * C (0.7) * C (0.7)
           + A * A * A
           + B * B * B;
         F   : constant Real := Ops.Powf (Sum, -C (2.0 / 3.0));
         Da  : constant Real :=
           C (1.615) / C (3.0) * Ops.Powf (Gz, -C (2.0 / 3.0));
         Db  : constant Real := K / (C (2.0) * Ops.Sqrt (Gz));
         Sg  : constant Real := A * A * Da + B * B * Db;
         Dk  : constant Real := -C (22.0) / (C (6.0) * (One + C (22.0) * P));
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "re,pr,d_over_l",
              [R, P, L],
              [Re.Std_Dev, Pr.Std_Dev, D_Over_L.Std_Dev],
              [-C (Top), C (0.1), -C (Top)],
              [C (2300.0), C (1000.0), C (Top)],
              [F * Sg * Gz / R,
               F * (Sg * Gz / P + B * B * B * Dk),
               F * Sg * Gz / L],
              Corr);
      end;
   end Vdi_Laminar_Mean_Nusselt_T;

   --  Nu = Lead (1 + c1 a + c2 a^2 + ...): the slope from Coef (c1 first).
   function Shah_Poly
     (Plain  : Estimate_Result;
      Aspect : U.Measured;
      Corr   : U.Correlation;
      Lead   : Long_Float;
      Coef   : U.Real_Array) return U.Result;
   function Shah_Poly
     (Plain  : Estimate_Result;
      Aspect : U.Measured;
      Corr   : U.Correlation;
      Lead   : Long_Float;
      Coef   : U.Real_Array) return U.Result is
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         A : constant Real := Aspect.Value;
         S : Real := Zero;
      begin
         --  Slope of 1 + c1 a + c2 a^2 + ...; Coef (1) is c1.
         for K in reverse Coef'Range loop
            S := S * A + C (Long_Float (K)) * Coef (K);
         end loop;
         return
           U.Combine
             (Plain.Value.Value,
              "aspect",
              [A],
              [Aspect.Std_Dev],
              [-C (Top)],
              [C (Top)],
              [C (Lead) * S],
              Corr);
      end;
   end Shah_Poly;

   function Shah_London_Rectangular_Nusselt_T
     (Aspect : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Shah_Poly
         (Shah_London_Rectangular_Nusselt_T (Aspect.Value),
          Aspect,
          Corr,
          7.541,
          [C (-2.610), C (4.970), C (-5.119), C (2.702), C (-0.548)]));

   function Shah_London_Rectangular_Nusselt_H1
     (Aspect : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is (Shah_Poly
         (Shah_London_Rectangular_Nusselt_H1 (Aspect.Value),
          Aspect,
          Corr,
          8.235,
          [C (-2.0421), C (3.0853), C (-2.4765), C (1.0578), C (-0.1861)]));
end Ricemath_Ht_Conv.Internal_Laminar;
