with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Enclosure is
   package Ops is new Float_Ops (Real_Type);
   function C (V : Long_Float) return Real_Type renames Ops.From_F64;
   Top : constant Long_Float := Long_Float'Last;

   function Globe_Dropkin_Horizontal_Enclosure_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Result :=
        Globe_Dropkin_Horizontal_Enclosure_Nusselt (Ra.Value, Pr.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Nu : constant Real := Plain.Value.Value;
      begin
         return
           U.Combine
             (Nu,
              "ra,pr",
              [Ra.Value, Pr.Value],
              [Ra.Std_Dev, Pr.Std_Dev],
              [C (3.0E5), -C (Top)],
              [C (7.0E9), C (Top)],
              [Nu / (C (3.0) * Ra.Value), C (0.074) * Nu / Pr.Value],
              Corr);
      end;
   end Globe_Dropkin_Horizontal_Enclosure_Nusselt;

   function Macgregor_Emery_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result
   is
      Plain : constant Result :=
        Macgregor_Emery_Vertical_Enclosure_Nusselt
          (Ra.Value, Pr.Value, H_Over_L.Value);
   begin
      if Plain.Kind /= Success then
         return U.Fail (Plain);
      end if;
      declare
         Nu : constant Real := Plain.Value.Value;
      begin
         return
           U.Combine
             (Nu,
              "ra,pr,h_over_l",
              [Ra.Value, Pr.Value, H_Over_L.Value],
              [Ra.Std_Dev, Pr.Std_Dev, H_Over_L.Std_Dev],
              [C (1.0E4), One, C (10.0)],
              [C (1.0E7), C (2.0E4), C (40.0)],
              [C (0.25) * Nu / Ra.Value,
               C (0.012) * Nu / Pr.Value,
               -C (0.3) * Nu / H_Over_L.Value],
              Corr);
      end;
   end Macgregor_Emery_Vertical_Enclosure_Nusselt;
end Ricemath_Ht_Conv.Enclosure;
