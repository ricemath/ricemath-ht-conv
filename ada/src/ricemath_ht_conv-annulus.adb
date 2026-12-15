with Ricemath_Ht_Conv.Correlation;

package body Ricemath_Ht_Conv.Annulus is
   package Engine is new Correlation (Numbers);
   use Engine;
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Ac, Ra, Pr, Diameter_Ratio));
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Asph, Ra, Pr, Diameter_Ratio));
end Ricemath_Ht_Conv.Annulus;
