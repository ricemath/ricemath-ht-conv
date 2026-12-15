with Ricemath_Ht_Conv.Plate_Enclosure_Core;

package body Ricemath_Ht_Conv.Flat_Plate is
   package Engine is new Plate_Enclosure_Core (Numbers);
   use Engine;
   function Flat_Plate_Laminar_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Ll, Re, Pr, One));
   function Flat_Plate_Laminar_Average_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (La, Re, Pr, One));
   function Flat_Plate_Turbulent_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Tl, Re, Pr, One));
   function Flat_Plate_Mixed_Average_Nusselt
     (Re, Pr, Re_C : Real_Type) return Estimate_Result
   is (Evaluate (Mix, Re, Pr, Re_C));
   function Churchill_Ozoe_Flat_Plate_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Co, Re, Pr, One));
   function Flat_Plate_Laminar_Heat_Flux_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Lq, Re, Pr, One));
   function Flat_Plate_Turbulent_Heat_Flux_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Tq, Re, Pr, One));
   function Churchill_Ozoe_Heat_Flux_Local_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Cq, Re, Pr, One));
   function Unheated_Start_Laminar_Factor
     (Xi_Over_X : Real_Type) return Scalar_Result
   is (Factor (Xi_Over_X, 0.75, -1.0 / 3.0));
   function Unheated_Start_Turbulent_Factor
     (Xi_Over_X : Real_Type) return Scalar_Result
   is (Factor (Xi_Over_X, 0.9, -1.0 / 9.0));
end Ricemath_Ht_Conv.Flat_Plate;
