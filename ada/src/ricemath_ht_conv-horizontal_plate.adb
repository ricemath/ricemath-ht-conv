with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Horizontal_Plate is
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real_Type);
   use Chk;
   use Ops;

   function Horizontal_Plate_Upper_Hot_Nusselt
     (Ra : Real_Type) return Estimate_Result
   is
      Nu : Real_Type;
   begin
      if Is_Bad (Ra, True) then
         return Bad ("ra", True);
      end if;
      if Ra <= From_F64 (1.0E7) then
         Nu := From_F64 (0.54) * Sqrt (Sqrt (Ra));
      else
         Nu := From_F64 (0.15) * Cbrt (Ra);
      end if;
      return Finish (Nu, (if Outside (Ra, 1.0E4, 1.0E11) then "ra" else ""));
   end Horizontal_Plate_Upper_Hot_Nusselt;

   function Horizontal_Plate_Lower_Hot_Nusselt
     (Ra : Real_Type) return Estimate_Result is
   begin
      if Is_Bad (Ra, True) then
         return Bad ("ra", True);
      end if;
      return
        Finish
          (From_F64 (0.27) * Sqrt (Sqrt (Ra)),
           (if Outside (Ra, 1.0E5, 1.0E10) then "ra" else ""));
   end Horizontal_Plate_Lower_Hot_Nusselt;

   function Horizontal_Plate_Upper_Hot_Nusselt
     (Ra : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Horizontal_Plate_Upper_Hot_Nusselt (Ra.Value);
      Seam  : constant Real_Type := From_F64 (1.0E7);

      function Side_Value (X : Real_Type; Side : Natural) return Real_Type;
      function Side_Value (X : Real_Type; Side : Natural) return Real_Type is
      begin
         if Side = 0 then
            return From_F64 (0.54) * Sqrt (Sqrt (X));
         end if;
         return From_F64 (0.15) * Cbrt (X);
      end Side_Value;

      function Form (Side : Natural) return U.Result;
      function Form (Side : Natural) return U.Result is
         Nu : constant Real_Type := Side_Value (Ra.Value, Side);
      begin
         return
           U.Combine
             (Plain.Value.Value,
              "ra",
              [Ra.Value],
              [Ra.Std_Dev],
              [From_F64 (1.0E4)],
              [From_F64 (1.0E11)],
              [(if Side = 0
                then Nu / (Two * Two * Ra.Value)
                else Nu / (From_F64 (3.0) * Ra.Value))],
              Corr);
      end Form;

      First : constant Natural := (if Ra.Value > Seam then 1 else 0);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      if Ra.Std_Dev > Zero and then abs (Ra.Value - Seam) <= Two * Ra.Std_Dev
      then
         return
           U.Across_Seam
             (U.Larger (Form (First), Form (1 - First)),
              abs (Side_Value (Seam, 1) - Side_Value (Seam, 0)),
              "ra");
      end if;
      return Form (First);
   end Horizontal_Plate_Upper_Hot_Nusselt;

   function Horizontal_Plate_Lower_Hot_Nusselt
     (Ra : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Estimate_Result :=
        Horizontal_Plate_Lower_Hot_Nusselt (Ra.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      return
        U.Combine
          (Plain.Value.Value,
           "ra",
           [Ra.Value],
           [Ra.Std_Dev],
           [From_F64 (1.0E5)],
           [From_F64 (1.0E10)],
           [Plain.Value.Value / (Two * Two * Ra.Value)],
           Corr);
   end Horizontal_Plate_Lower_Hot_Nusselt;
end Ricemath_Ht_Conv.Horizontal_Plate;
