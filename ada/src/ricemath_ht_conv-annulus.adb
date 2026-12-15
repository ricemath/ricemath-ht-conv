with Ricemath_Ht_Conv.Correlation;

package body Ricemath_Ht_Conv.Annulus is
   subtype Real is Real_Type;
   package Engine is new Correlation (Numbers);
   use Engine;
   function Concentric_Cylinders_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real) return Estimate_Result
   is (Evaluate (Cylinders, Ra, Pr, Diameter_Ratio));
   function Concentric_Spheres_Conductivity_Ratio
     (Ra, Pr, Diameter_Ratio : Real) return Estimate_Result
   is (Evaluate (Spheres, Ra, Pr, Diameter_Ratio));
end Ricemath_Ht_Conv.Annulus;
