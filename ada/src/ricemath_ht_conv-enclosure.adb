with Ricemath_Ht_Conv.Plate_Enclosure_Core;

package body Ricemath_Ht_Conv.Enclosure is
   package Engine is new Plate_Enclosure_Core (Numbers);
   use Engine;
   function Hollands_Horizontal_Enclosure_Nusselt
     (Ra : Real_Type) return Estimate_Result
   is (Evaluate (Ho, Ra, One, One));
   function Globe_Dropkin_Horizontal_Enclosure_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Gd, Ra, Pr, One));
   function Catton_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : Real_Type) return Estimate_Result
   is (Evaluate (Ca, Ra, Pr, H_Over_L));
   function Macgregor_Emery_Vertical_Enclosure_Nusselt
     (Ra, Pr, H_Over_L : Real_Type) return Estimate_Result
   is (Evaluate (Me, Ra, Pr, H_Over_L));
end Ricemath_Ht_Conv.Enclosure;
